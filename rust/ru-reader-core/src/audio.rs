use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use anyhow::{bail, Context, Result};
use rodio::{OutputStream, Sink, Source};

pub const SAMPLE_RATE: u32 = 24_000;

pub fn trim_edges(audio: &[f32], rate: u32, lead_ms: u32, tail_ms: u32) -> Vec<f32> {
    let threshold = 0.01f32;
    let Some(first) = audio.iter().position(|s| s.abs() > threshold) else {
        return Vec::new();
    };
    let last = audio
        .iter()
        .rposition(|s| s.abs() > threshold)
        .unwrap_or(first);
    let lead = (rate as f32 * lead_ms as f32 / 1000.0) as usize;
    let tail = (rate as f32 * tail_ms as f32 / 1000.0) as usize;
    audio[first.saturating_sub(lead)..(last + 1 + tail).min(audio.len())].to_vec()
}

pub fn atempo(audio: &[f32], rate: u32, speed: f32) -> Vec<f32> {
    if audio.is_empty() || speed <= 0.0 || (speed - 1.0).abs() < 0.005 {
        return audio.to_vec();
    }
    match run_ffmpeg(audio, rate, speed.clamp(0.5, 2.0)) {
        Ok(out) if !out.is_empty() => out,
        _ => resample(audio, speed),
    }
}

fn run_ffmpeg(audio: &[f32], rate: u32, speed: f32) -> Result<Vec<f32>> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "f32le",
            "-ar",
            &rate.to_string(),
            "-ac",
            "1",
            "-i",
            "pipe:0",
            "-filter:a",
            &format!("atempo={speed:.3}"),
            "-f",
            "f32le",
            "-ac",
            "1",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("start ffmpeg")?;
    let mut stdin = child.stdin.take().context("ffmpeg stdin")?;
    let raw: Vec<u8> = audio.iter().flat_map(|s| s.to_le_bytes()).collect();
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(&raw);
    });
    let output = child.wait_with_output()?;
    let _ = writer.join();
    if !output.status.success() {
        bail!("ffmpeg exited {}", output.status);
    }
    Ok(output
        .stdout
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect())
}

fn resample(audio: &[f32], speed: f32) -> Vec<f32> {
    let count = ((audio.len() as f32) / speed).round().max(1.0) as usize;
    if count == audio.len() {
        return audio.to_vec();
    }
    (0..count)
        .map(|index| {
            let position = index as f32 * (audio.len() - 1) as f32 / (count - 1).max(1) as f32;
            let left = position.floor() as usize;
            let right = (left + 1).min(audio.len() - 1);
            let frac = position - left as f32;
            audio[left] * (1.0 - frac) + audio[right] * frac
        })
        .collect()
}

pub fn crossfade_join(pieces: &[Vec<f32>], rate: u32) -> Vec<f32> {
    let fade = ((rate as f32 * 0.012) as usize).max(1);
    let mut out: Vec<f32> = Vec::new();
    for piece in pieces {
        if piece.is_empty() {
            continue;
        }
        if out.is_empty() {
            out.extend_from_slice(piece);
            continue;
        }
        let overlap = fade.min(out.len()).min(piece.len());
        let start = out.len() - overlap;
        for index in 0..overlap {
            let m = index as f32 / overlap as f32;
            out[start + index] = out[start + index] * (1.0 - m) + piece[index] * m;
        }
        out.extend_from_slice(&piece[overlap..]);
    }
    out
}

pub struct CacheEntry {
    pub path: PathBuf,
    pub size: u64,
    pub modified: SystemTime,
}

pub fn cache_entries(dir: &Path) -> Vec<CacheEntry> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| {
                    let meta = entry.metadata().ok()?;
                    meta.is_file().then(|| CacheEntry {
                        path: entry.path(),
                        size: meta.len(),
                        modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn trim_cache(dir: &Path, limit_mb: u64) -> (usize, u64) {
    let limit = limit_mb * 1024 * 1024;
    if limit == 0 {
        return (0, 0);
    }
    let mut files = cache_entries(dir);
    let mut total: u64 = files.iter().map(|file| file.size).sum();
    if total <= limit {
        return (0, 0);
    }
    files.sort_by_key(|file| file.modified);
    let mut removed = 0;
    let mut freed = 0;
    for file in files {
        if total <= limit {
            break;
        }
        if std::fs::remove_file(&file.path).is_ok() {
            total -= file.size;
            freed += file.size;
            removed += 1;
        }
    }
    (removed, freed)
}

pub fn save_wav(path: &Path, audio: &[f32], rate: u32) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .with_context(|| format!("create {}", path.display()))?;
    for sample in audio {
        writer.write_sample((sample.clamp(-1.0, 1.0) * 32767.0).round() as i16)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn load_wav(path: &Path) -> Result<(Vec<f32>, u32, u16)> {
    let mut reader = hound::WavReader::open(path)
        .with_context(|| format!("open {}", path.display()))?;
    let spec = reader.spec();
    let audio = match (spec.sample_format, spec.bits_per_sample) {
        (hound::SampleFormat::Float, 32) => reader.samples::<f32>().collect::<Result<_, _>>()?,
        (hound::SampleFormat::Int, 16) => reader
            .samples::<i16>()
            .map(|s| s.map(|v| v as f32 / 32768.0))
            .collect::<Result<_, _>>()?,
        (format, bits) => bail!("unsupported WAV: {format:?} {bits} bit"),
    };
    Ok((audio, spec.sample_rate, spec.channels))
}

pub enum AudioCmd {
    Play {
        samples: Vec<f32>,
        rate: u32,
        volume: f32,
    },
    Stop,
    Volume(f32),
}

#[derive(Clone)]
pub struct AudioHandle {
    tx: Sender<AudioCmd>,
    pub playing: Arc<AtomicBool>,
    volume: Arc<AtomicU32>,
}

impl AudioHandle {
    pub fn start() -> Self {
        let (tx, rx) = channel();
        let playing = Arc::new(AtomicBool::new(false));
        let volume = Arc::new(AtomicU32::new(1.0f32.to_bits()));
        thread::Builder::new()
            .name("audio".into())
            .spawn({
                let playing = playing.clone();
                let volume = volume.clone();
                move || playback_loop(rx, playing, volume)
            })
            .expect("spawn audio thread");
        Self { tx, playing, volume }
    }

    pub fn play(&self, samples: Vec<f32>, rate: u32) {
        let volume = f32::from_bits(self.volume.load(Ordering::Relaxed));
        let _ = self.tx.send(AudioCmd::Play {
            samples,
            rate,
            volume,
        });
    }

    pub fn stop(&self) {
        let _ = self.tx.send(AudioCmd::Stop);
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume
            .store(volume.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
        let _ = self.tx.send(AudioCmd::Volume(volume));
    }
}

fn playback_loop(rx: Receiver<AudioCmd>, playing: Arc<AtomicBool>, volume: Arc<AtomicU32>) {
    let (stream, handle) = match OutputStream::try_default() {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("[audio] no output device: {error}");
            while let Ok(command) = rx.recv() {
                if let AudioCmd::Stop = command {
                    playing.store(false, Ordering::Relaxed);
                }
            }
            return;
        }
    };
    let _stream = stream;
    let mut sink: Option<Sink> = None;
    loop {
        if sink.as_ref().is_some_and(Sink::empty) {
            sink = None;
            playing.store(false, Ordering::Relaxed);
        }
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(AudioCmd::Play {
                samples,
                rate,
                volume: level,
            }) => {
                if let Some(old) = sink.take() {
                    old.stop();
                }
                match Sink::try_new(&handle) {
                    Ok(new_sink) => {
                        new_sink.set_volume(level);
                        new_sink.append(rodio::buffer::SamplesBuffer::new(1, rate, samples).buffered());
                        new_sink.play();
                        playing.store(true, Ordering::Relaxed);
                        sink = Some(new_sink);
                        volume.store(level.to_bits(), Ordering::Relaxed);
                    }
                    Err(error) => {
                        eprintln!("[audio] sink failed: {error}");
                        playing.store(false, Ordering::Relaxed);
                    }
                }
            }
            Ok(AudioCmd::Stop) => {
                if let Some(old) = sink.take() {
                    old.stop();
                }
                playing.store(false, Ordering::Relaxed);
            }
            Ok(AudioCmd::Volume(level)) => {
                if let Some(current) = &sink {
                    current.set_volume(level.clamp(0.0, 2.0));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn write_file(dir: &Path, name: &str, size: usize, age_secs: u64) {
        let path = dir.join(name);
        std::fs::write(&path, vec![0u8; size]).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(age_secs))
            .unwrap();
    }

    fn total_bytes(dir: &Path) -> u64 {
        cache_entries(dir).iter().map(|entry| entry.size).sum()
    }

    #[test]
    fn trim_cache_drops_oldest_first_until_limit() {
        let dir = std::env::temp_dir().join(format!("ru-reader-trim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        write_file(&dir, "oldest.wav", 1024 * 1024, 400);
        write_file(&dir, "older.wav", 1024 * 1024, 300);
        write_file(&dir, "newer.wav", 1024 * 1024, 200);
        write_file(&dir, "newest.wav", 1024 * 1024, 100);
        assert_eq!(total_bytes(&dir), 4 * 1024 * 1024);

        assert_eq!(trim_cache(&dir, 2), (2, 2 * 1024 * 1024));
        assert!(!dir.join("oldest.wav").exists());
        assert!(!dir.join("older.wav").exists());
        assert!(dir.join("newer.wav").exists());
        assert!(dir.join("newest.wav").exists());
        assert_eq!(total_bytes(&dir), 2 * 1024 * 1024);

        assert_eq!(trim_cache(&dir, 2), (0, 0));
        assert_eq!(trim_cache(&dir, 0), (0, 0));
        assert_eq!(total_bytes(&dir), 2 * 1024 * 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn trim_cache_on_missing_dir_is_a_noop() {
        let dir = std::env::temp_dir().join("ru-reader-trim-does-not-exist");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(trim_cache(&dir, 10), (0, 0));
    }
}
