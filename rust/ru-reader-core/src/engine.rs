use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::audio::{self, AudioHandle};
use crate::config::{self, ServerConfig};
use crate::pauses::PauseSettings;
use crate::platform;
use crate::qwen::{
    self, QwenEngine, Sampling, VoiceRefData, DEFAULT_TEMPERATURE, DEFAULT_TOP_K, DEFAULT_TOP_P,
};
use crate::runs;
use crate::text::{self, PauseOptions};

#[derive(Clone, Debug)]
pub struct Settings {
    pub voice: String,
    pub speed: f32,
    pub volume: f32,
    pub seed: i64,
    pub max_run_chars: usize,
    pub stream_chars: usize,
    pub cache_mb: u64,
    pub pauses: PauseSettings,
    pub sampling: Sampling,
}

fn as_f32(value: Option<Value>, fallback: f32) -> f32 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(fallback as f64) as f32,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(fallback),
        _ => fallback,
    }
}

fn as_i64(value: Option<Value>, fallback: i64) -> i64 {
    match value {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(fallback),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(fallback),
        _ => fallback,
    }
}

impl Settings {
    pub fn load(server: &ServerConfig) -> Self {
        let over = server.settings.clone().unwrap_or_else(|| json!({}));
        let pick = |key: &str| over.get(key).cloned();
        let qwen_pick = |key: &str| pick(key).or_else(|| over.get("qwen").and_then(|v| v.get(key)).cloned());
        let voice = match server.voice.trim() {
            "" => pick("voice").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default(),
            voice => voice.to_string(),
        };
        let max_run_chars = as_i64(qwen_pick("max_run_chars"), 600).clamp(0, 2000);
        let default_pauses = over.get("engine").and_then(Value::as_str) != Some("native");
        Self {
            voice,
            speed: as_f32(pick("speed"), config::DEFAULT_SPEED).clamp(0.5, 2.0),
            volume: as_f32(pick("volume"), 1.0).clamp(0.0, 2.0),
            seed: as_i64(pick("seed"), as_i64(qwen_pick("seed"), server.seed)),
            max_run_chars: if max_run_chars == 0 { 600 } else { max_run_chars as usize },
            stream_chars: as_i64(qwen_pick("stream_chars"), 1800).clamp(120, 2600) as usize,
            cache_mb: as_i64(pick("cache_mb"), 500).clamp(0, 100_000) as u64,
            pauses: PauseSettings::from_value(pick("pauses").as_ref(), default_pauses),
            sampling: Sampling {
                temperature: as_f32(qwen_pick("temperature"), DEFAULT_TEMPERATURE),
                top_k: as_i64(qwen_pick("top_k"), DEFAULT_TOP_K as i64) as i32,
                top_p: as_f32(qwen_pick("top_p"), DEFAULT_TOP_P),
                repetition_penalty: qwen_pick("repetition_penalty").and_then(|v| v.as_f64()).map(|v| v as f32),
                subtalker_temperature: as_f32(qwen_pick("subtalker_temperature"), DEFAULT_TEMPERATURE),
                subtalker_top_k: as_i64(qwen_pick("subtalker_top_k"), DEFAULT_TOP_K as i64) as i32,
                subtalker_top_p: as_f32(qwen_pick("subtalker_top_p"), DEFAULT_TOP_P),
            },
        }
    }

    pub fn pause_options(&self) -> PauseOptions {
        let seconds = |ms: u32| ms as f32 / 1000.0;
        PauseOptions {
            dash: seconds(self.pauses.em_dash_ms),
            paren: seconds(self.pauses.paren_ms),
            long_comma_words: self.pauses.long_comma_words as usize,
            long_comma_ms: seconds(self.pauses.long_comma_ms),
            paragraph: seconds(self.pauses.paragraph_target_ms),
        }
    }

    pub fn fingerprint(&self) -> String {
        format!(
            "voice={}|seed={}|max_run={}|pauses={}:{}:{}:{}:{}:{}:{}:{}:{}|smp={:.3}:{}:{:.3}:{:?}:{:.3}:{}:{:.3}|trim=25:75",
            self.voice,
            self.seed,
            self.max_run_chars,
            self.pauses.enabled,
            self.pauses.comma_target_ms,
            self.pauses.sentence_target_ms,
            self.pauses.sentence_min_ms,
            self.pauses.paragraph_target_ms,
            self.pauses.paragraph_min_ms,
            self.pauses.max_ms,
            self.pauses.em_dash_ms,
            self.pauses.paren_ms,
            self.sampling.temperature,
            self.sampling.top_k,
            self.sampling.top_p,
            self.sampling.repetition_penalty,
            self.sampling.subtalker_temperature,
            self.sampling.subtalker_top_k,
            self.sampling.subtalker_top_p,
        )
    }
}

#[derive(Default)]
pub struct State {
    pub busy: AtomicBool,
    pub playing: Arc<AtomicBool>,
    pub loaded: AtomicBool,
    pub voice: Mutex<String>,
    pub hotkey: Mutex<String>,
    pub status: Mutex<String>,
    pub error: Mutex<Option<String>>,
    pub rtf: AtomicU32,
    pub done: AtomicUsize,
    pub total: AtomicUsize,
}

pub enum Command {
    Speak {
        text: String,
        source: String,
        generation: u64,
    },
    SpeakSelection {
        generation: u64,
    },
    Stop,
    Shutdown,
}

pub struct Engine {
    pub state: Arc<State>,
    pub audio: AudioHandle,
    tx: Sender<Command>,
    generation: Arc<AtomicU64>,
    settings: Arc<Mutex<Settings>>,
}

impl Engine {
    pub fn spawn(settings: Settings) -> Self {
        let audio = AudioHandle::start();
        let mut state = State::default();
        state.playing = audio.playing.clone();
        state.voice = Mutex::new(settings.voice.clone());
        let state = Arc::new(state);
        audio.set_volume(settings.volume);

        let (tx, rx) = channel();
        let generation = Arc::new(AtomicU64::new(0));
        let settings = Arc::new(Mutex::new(settings));
        thread::Builder::new()
            .name("synth".into())
            .spawn({
                let state = state.clone();
                let audio = audio.clone();
                let generation = generation.clone();
                let settings = settings.clone();
                move || {
                    Worker {
                        state,
                        audio,
                        generation,
                        settings,
                        engine: None,
                        voices: [None, None],
                        cache: config::cache_dir(),
                    }
                    .run(rx)
                }
            })
            .expect("spawn synth thread");
        Self {
            state,
            audio,
            tx,
            generation,
            settings,
        }
    }

    fn next_generation(&self) -> u64 {
        *self.state.error.lock().unwrap() = None;
        self.generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn speak(&self, text: &str, source: &str) {
        let _ = self.tx.send(Command::Speak {
            text: text.to_string(),
            source: source.to_string(),
            generation: self.next_generation(),
        });
    }

    pub fn speak_selection(&self) {
        let _ = self.tx.send(Command::SpeakSelection {
            generation: self.next_generation(),
        });
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.audio.stop();
        self.state.busy.store(false, Ordering::SeqCst);
        *self.state.status.lock().unwrap() = "остановлено".to_string();
        let _ = self.tx.send(Command::Stop);
    }

    pub fn toggle(&self) {
        if self.state.busy.load(Ordering::SeqCst) || self.state.playing.load(Ordering::SeqCst) {
            self.stop();
        } else {
            self.speak_selection();
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn update_settings(&self, settings: Settings) {
        self.audio.set_volume(settings.volume);
        *self.state.voice.lock().unwrap() = settings.voice.clone();
        *self.settings.lock().unwrap() = settings;
    }

    pub fn set_hotkey(&self, hotkey: &str) {
        *self.state.hotkey.lock().unwrap() = hotkey.to_string();
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(Command::Shutdown);
        self.audio.stop();
    }
}

struct Worker {
    state: Arc<State>,
    audio: AudioHandle,
    generation: Arc<AtomicU64>,
    settings: Arc<Mutex<Settings>>,
    engine: Option<QwenEngine>,
    voices: [Option<(String, VoiceRefData)>; 2],
    cache: PathBuf,
}

impl Worker {
    fn cancelled(&self, generation: u64) -> bool {
        self.generation.load(Ordering::SeqCst) != generation
    }

    fn status(&self, text: impl Into<String>) {
        *self.state.status.lock().unwrap() = text.into();
    }

    fn warn(&self, text: String) {
        eprintln!("[worker] {text}");
        *self.state.error.lock().unwrap() = Some(text);
    }

    fn ensure_engine(&mut self) -> Result<()> {
        if self.engine.is_some() {
            return Ok(());
        }
        self.status("загрузка модели…");
        let paths = qwen::Paths::default()?;
        let engine = QwenEngine::load(&paths).context("load qwen.dll")?;
        self.engine = Some(engine);
        self.state.loaded.store(true, Ordering::SeqCst);
        eprintln!("[worker] qwen ready");
        Ok(())
    }

    fn ensure_voice(&mut self, english: bool) -> Result<()> {
        let settings = self.settings.lock().unwrap().clone();
        let slot = english as usize;
        let same = self.voices[slot]
            .as_ref()
            .is_some_and(|(id, _)| id == &settings.voice);
        let Some(directory) = config::voice_dir(&settings.voice) else {
            self.voices[slot] = None;
            return if english || settings.voice.is_empty() {
                Ok(())
            } else {
                bail!("voice not found: {}", settings.voice)
            };
        };
        if english && !directory.join("reference.en.wav").exists() {
            self.voices[slot] = None;
            return Ok(());
        }
        if same {
            return Ok(());
        }
        if !english {
            self.status("подготовка голоса…");
        }
        self.voices[slot] = None;
        let reference = if english { "reference.en" } else { "reference" };
        let voice = qwen::load_voice_named(&directory, reference)?;
        let handle = self
            .engine
            .as_mut()
            .ok_or_else(|| anyhow!("engine is not loaded"))?
            .voice_ref(&voice)?;
        eprintln!(
            "[worker] {reference} voice ready (prompt {:?})",
            handle.text.chars().take(20).collect::<String>()
        );
        self.voices[slot] = Some((settings.voice.clone(), handle));
        Ok(())
    }

    fn cache_path(&self, text: &str, english: bool) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(self.settings.lock().unwrap().fingerprint().as_bytes());
        hasher.update(if english { b"|en|" } else { b"|ru|" });
        hasher.update(text.as_bytes());
        let name: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        self.cache.join(format!("{name}.wav"))
    }

    fn synth_piece(&mut self, text: &str, english: bool, generation: u64) -> Result<(Vec<f32>, u32)> {
        let path = self.cache_path(text, english);
        if let Ok((samples, rate, _)) = audio::load_wav(&path) {
            if !samples.is_empty() {
                return Ok((samples, rate));
            }
        }
        if self.cancelled(generation) {
            return Err(anyhow!("cancelled"));
        }
        let settings = self.settings.lock().unwrap().clone();
        self.ensure_engine()?;
        self.ensure_voice(false)?;
        if english {
            self.ensure_voice(true)?;
        }
        let voice = self.voices[english as usize].as_ref().map(|(_, handle)| handle);
        let lang = if english { "English" } else { "Russian" };
        let engine = self
            .engine
            .as_mut()
            .ok_or_else(|| anyhow!("engine is not loaded"))?;
        let (samples, rate) = engine.synthesize(text, voice, lang, settings.seed, &settings.sampling)?;
        let samples = audio::trim_edges(&samples, rate, 25, 75);
        let samples = settings.pauses.shorten(&samples, rate);
        let _ = audio::save_wav(&path, &samples, rate);
        audio::trim_cache(&self.cache, settings.cache_mb);
        Ok((samples, rate))
    }

    fn speak(&mut self, text: &str, generation: u64) -> Result<()> {
        let started = Instant::now();
        self.state.busy.store(true, Ordering::SeqCst);
        let result = self.render(text, generation, started);
        self.state.busy.store(false, Ordering::SeqCst);
        result
    }

    fn render(&mut self, text: &str, generation: u64, started: Instant) -> Result<()> {
        self.status("синтез…");
        let prepared = crate::prepare::prepare(text);
        let settings = self.settings.lock().unwrap().clone();
        if prepared.trim().is_empty() {
            self.status("пустой текст");
            return Ok(());
        }
        let parts = text::chunks(&prepared, settings.stream_chars);
        self.ensure_engine()?;
        self.ensure_voice(false)?;
        if let Err(error) = self.ensure_voice(true) {
            eprintln!("[worker] english reference unavailable: {error:#}");
        }
        let english_ready = self.voices[1].is_some();
        let pause_opts = settings.pause_options();
        eprintln!(
            "[worker] prepared: {:?}",
            prepared.chars().take(100).collect::<String>()
        );

        let mut out: Vec<f32> = Vec::new();
        let mut rate = audio::SAMPLE_RATE;
        let mut total_runs = 0usize;
        for part in &parts {
            let segments = text::split_pauses(part, &pause_opts);
            let segments = if segments.is_empty() {
                vec![(part.clone(), 0.0f32)]
            } else {
                segments
            };
            for (segment, pause) in segments {
                let softened = text::soften_parens(&segment);
                let (texts, langs) = english_ready
                    .then(|| runs::plan_languages(&softened, "Russian", "English"))
                    .flatten()
                    .unwrap_or_else(|| (vec![softened], vec!["Russian".to_string()]));
                let mut pieces: Vec<Vec<f32>> = Vec::new();
                for (run_text, language) in texts.into_iter().zip(langs) {
                    let english = language.eq_ignore_ascii_case("english");
                    for chunk in text::split_long(&run_text, settings.max_run_chars) {
                        if self.cancelled(generation) {
                            return Ok(());
                        }
                        total_runs += 1;
                        self.status(format!("синтез {total_runs}"));
                        match self.synth_piece(&chunk, english, generation) {
                            Ok((piece, piece_rate)) => {
                                rate = piece_rate;
                                pieces.push(piece);
                                self.state.done.store(total_runs, Ordering::SeqCst);
                            }
                            Err(error) => {
                                if self.cancelled(generation) {
                                    return Ok(());
                                }
                                self.warn(format!("фрагмент не озвучен: {error:#}"));
                            }
                        }
                    }
                }
                let mut segment = audio::crossfade_join(&pieces, rate);
                segment.extend(std::iter::repeat(0.0).take((rate as f32 * pause) as usize));
                out.extend(segment);
            }
        }
        self.state.total.store(total_runs, Ordering::SeqCst);
        if out.is_empty() {
            return Err(anyhow!("ни один фрагмент не озвучен"));
        }
        if self.cancelled(generation) {
            return Ok(());
        }
        let elapsed = started.elapsed().as_secs_f32();
        let audio_seconds = out.len() as f32 / rate as f32;
        let rtf = elapsed / audio_seconds.max(0.1);
        self.state.rtf.store(rtf.to_bits(), Ordering::SeqCst);
        eprintln!("[worker] {audio_seconds:.1}s audio in {elapsed:.1}s (RTF {rtf:.2})");
        let out = audio::atempo(&out, rate, settings.speed);
        if let Ok(path) = std::env::var("RU_READER_SAVE_FINAL") {
            let _ = audio::save_wav(std::path::Path::new(&path), &out, rate);
        }
        if self.cancelled(generation) {
            return Ok(());
        }
        self.status("чтение");
        self.audio.play(out, rate);
        Ok(())
    }

    fn run(mut self, rx: Receiver<Command>) {
        let _ = std::fs::create_dir_all(&self.cache);
        self.status("прогрев…");
        let (removed, _) = audio::trim_cache(&self.cache, self.settings.lock().unwrap().cache_mb);
        if removed > 0 {
            eprintln!("[worker] cache trimmed at start: {removed} file(s)");
        }
        let _ = crate::prepare::prepare("Прогрев акцентуатора.");
        match self.ensure_engine() {
            Ok(()) => {
                let voice = self.settings.lock().unwrap().voice.clone();
                if !voice.is_empty() {
                    if let Err(error) = self.ensure_voice(false) {
                        self.warn(format!("голос не загружен: {error:#}"));
                    }
                }
                self.status("готово");
            }
            Err(error) => {
                self.warn(format!("модель не загружена: {error:#}"));
                self.status("ошибка загрузки модели");
            }
        }
        loop {
            let Ok(command) = rx.recv() else {
                return;
            };
            let (text, generation) = match command {
                Command::Speak {
                    text,
                    source,
                    generation,
                } => {
                    eprintln!("[worker] speak from {source}: {} chars", text.chars().count());
                    (text, generation)
                }
                Command::SpeakSelection { generation } => {
                    match platform::read_selection().or_else(platform::read_clipboard) {
                        Some(text) if !text.trim().is_empty() => (text, generation),
                        _ => {
                            self.status("нет выделенного текста");
                            continue;
                        }
                    }
                }
                Command::Stop => {
                    self.audio.stop();
                    self.state.busy.store(false, Ordering::SeqCst);
                    continue;
                }
                Command::Shutdown => return,
            };
            if let Err(error) = self.speak(&text, generation) {
                self.warn(format!("{error:#}"));
                self.status("ошибка");
            }
        }
    }
}
