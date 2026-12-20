use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;

use anyhow::{anyhow, bail, Context, Result};

pub const SAMPLE_RATE: u32 = 24_000;
const ABI_VERSION: i32 = 7;

#[repr(C)]
struct InitParams {
    abi_version: c_int,
    talker_path: *const c_char,
    codec_path: *const c_char,
    use_fa: u8,
    clamp_fp16: u8,
    max_batch: c_int,
    codec_chunk_sec: f32,
    device: *const c_char,
    lora_path: *const c_char,
    lora_scale: f32,
}

#[repr(C)]
struct Audio {
    samples: *mut f32,
    n_samples: c_int,
    sample_rate: c_int,
    channels: c_int,
}

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Default)]
struct VoiceRef {
    ref_spk_emb: *mut f32,
    ref_spk_dim: c_int,
    ref_codes: *mut i32,
    ref_T: c_int,
    num_codebooks: c_int,
}

#[repr(C)]
#[allow(non_snake_case)]
struct TtsParams {
    abi_version: c_int,
    text: *const c_char,
    lang: *const c_char,
    instruct: *const c_char,
    speaker: *const c_char,
    ref_audio_24k: *const f32,
    ref_n_samples: c_int,
    ref_text: *const c_char,
    seed: i64,
    max_new_tokens: c_int,
    temperature: f32,
    top_k: c_int,
    top_p: f32,
    repetition_penalty: f32,
    subtalker_temperature: f32,
    subtalker_top_k: c_int,
    subtalker_top_p: f32,
    dump_dir: *const c_char,
    cancel: *mut c_void,
    cancel_user_data: *mut c_void,
    on_chunk: *mut c_void,
    on_chunk_user_data: *mut c_void,
    ref_spk_emb: *const f32,
    ref_spk_dim: c_int,
    ref_codes: *const i32,
    ref_T: c_int,
}

type QtLogSet = unsafe extern "C" fn(
    Option<unsafe extern "C" fn(c_int, *const c_char, *mut c_void)>,
    *mut c_void,
);
type QtInitDefaultParams = unsafe extern "C" fn(*mut InitParams);
type QtInit = unsafe extern "C" fn(*mut InitParams) -> *mut c_void;
type QtFree = unsafe extern "C" fn(*mut c_void);
type QtTtsDefaultParams = unsafe extern "C" fn(*mut TtsParams);
type QtSynthesize = unsafe extern "C" fn(*mut c_void, *mut TtsParams, *mut Audio) -> c_int;
type QtAudioFree = unsafe extern "C" fn(*mut Audio);
type QtExtractVoiceRef = unsafe extern "C" fn(*mut c_void, *const f32, c_int, *mut VoiceRef) -> c_int;
type QtVoiceRefFree = unsafe extern "C" fn(*mut VoiceRef);
type QtCStr = unsafe extern "C" fn() -> *const c_char;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
    fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
}

fn engine_path(path: &Path) -> Result<CString> {
    let text = path.to_string_lossy().into_owned();
    if text.is_ascii() {
        return Ok(CString::new(text)?);
    }
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut short = vec![0u16; wide.len() + 16];
    let mut len =
        unsafe { GetShortPathNameW(wide.as_ptr(), short.as_mut_ptr(), short.len() as u32) } as usize;
    if len > 0 && len >= short.len() {
        short = vec![0u16; len + 1];
        len = unsafe { GetShortPathNameW(wide.as_ptr(), short.as_mut_ptr(), short.len() as u32) } as usize;
    }
    let text = if len > 0 && len < short.len() {
        String::from_utf16_lossy(&short[..len])
    } else {
        text
    };
    if !text.is_ascii() {
        bail!("model path has non-ASCII characters without a short name: {}", path.display());
    }
    Ok(CString::new(text)?)
}

struct Dll(*mut c_void);

impl Dll {
    fn load(path: &Path) -> Result<Self> {
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error())
                .with_context(|| format!("LoadLibraryW {}", path.display()));
        }
        Ok(Self(handle))
    }

    unsafe fn sym<T>(&self, name: &str) -> Result<T> {
        let c_name = CString::new(name)?;
        let address = GetProcAddress(self.0, c_name.as_ptr() as *const u8);
        if address.is_null() {
            bail!("symbol not found: {name}");
        }
        Ok(std::mem::transmute_copy(&address))
    }
}

impl Drop for Dll {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

unsafe extern "C" fn log_cb(level: c_int, message: *const c_char, _user: *mut c_void) {
    if level < 2 || message.is_null() {
        return;
    }
    eprintln!("[qwen {level}] {}", CStr::from_ptr(message).to_string_lossy());
}

pub struct Paths {
    pub engine_dir: PathBuf,
    pub cuda_dir: PathBuf,
    pub model: PathBuf,
    pub codec: PathBuf,
    pub lora: PathBuf,
}

impl Paths {
    pub fn default() -> Result<Self> {
        let local = std::env::var_os("LOCALAPPDATA")
            .ok_or_else(|| anyhow!("LOCALAPPDATA is not set"))?;
        let root = PathBuf::from(local).join("ru-reader").join("models").join("qwen-gguf");
        Ok(Self {
            engine_dir: root.join("engine"),
            cuda_dir: root.join("cuda"),
            model: root.join("qwen-talker-1.7b-base-Q8_0.gguf"),
            codec: root.join("qwen-tokenizer-12hz-Q8_0.gguf"),
            lora: root.join("ru-stress-lora.safetensors"),
        })
    }
}

pub struct Voice {
    pub samples: Vec<f32>,
    pub text: String,
}

pub const DEFAULT_TEMPERATURE: f32 = 0.6;
pub const DEFAULT_TOP_K: i32 = 50;
pub const DEFAULT_TOP_P: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
pub struct Sampling {
    pub temperature: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub repetition_penalty: Option<f32>,
    pub subtalker_temperature: f32,
    pub subtalker_top_k: i32,
    pub subtalker_top_p: f32,
}

impl Default for Sampling {
    fn default() -> Self {
        Self {
            temperature: DEFAULT_TEMPERATURE,
            top_k: DEFAULT_TOP_K,
            top_p: DEFAULT_TOP_P,
            repetition_penalty: None,
            subtalker_temperature: DEFAULT_TEMPERATURE,
            subtalker_top_k: DEFAULT_TOP_K,
            subtalker_top_p: DEFAULT_TOP_P,
        }
    }
}

pub struct VoiceRefData {
    raw: VoiceRef,
    pub text: String,
    free: QtVoiceRefFree,
    _not_send: std::marker::PhantomData<*mut c_void>,
}

impl Drop for VoiceRefData {
    fn drop(&mut self) {
        unsafe {
            (self.free)(&mut self.raw);
        }
    }
}

pub fn load_voice_named(directory: &Path, stem: &str) -> Result<Voice> {
    let samples = read_wav_24k(&directory.join(format!("{stem}.wav")))?;
    let text = std::fs::read_to_string(directory.join(format!("{stem}.txt"))).unwrap_or_default();
    Ok(Voice {
        samples,
        text: text.trim().to_string(),
    })
}

fn read_wav_24k(path: &Path) -> Result<Vec<f32>> {
    let (samples, rate, channels) = crate::audio::load_wav(path)?;
    if rate != SAMPLE_RATE {
        bail!("reference must be 24 kHz, got {rate}");
    }
    if channels != 1 {
        bail!("reference must be mono, got {channels} channels");
    }
    Ok(samples)
}

pub struct QwenEngine {
    _dll: Dll,
    ctx: *mut c_void,
    last_error: QtCStr,
    tts_default: QtTtsDefaultParams,
    synthesize: QtSynthesize,
    audio_free: QtAudioFree,
    extract_voice: QtExtractVoiceRef,
    voice_free: QtVoiceRefFree,
    free: QtFree,
}

impl QwenEngine {
    pub fn load(paths: &Paths) -> Result<Self> {
        let old_path = std::env::var("PATH").unwrap_or_default();
        std::env::set_var(
            "PATH",
            format!(
                "{};{};{}",
                paths.cuda_dir.display(),
                paths.engine_dir.display(),
                old_path
            ),
        );

        let old_dir = std::env::current_dir().ok();
        std::env::set_current_dir(&paths.engine_dir).ok();
        let dll = Dll::load(&paths.engine_dir.join("qwen.dll"));
        if let Some(dir) = old_dir {
            std::env::set_current_dir(dir).ok();
        }
        let dll = dll?;

        unsafe {
            let log_set: QtLogSet = dll.sym("qt_log_set")?;
            log_set(Some(log_cb), ptr::null_mut());
            let version: QtCStr = dll.sym("qt_version")?;
            eprintln!("[qwen] engine {}", CStr::from_ptr(version()).to_string_lossy());
            let last_error: QtCStr = dll.sym("qt_last_error")?;
            let init_default: QtInitDefaultParams = dll.sym("qt_init_default_params")?;
            let init: QtInit = dll.sym("qt_init")?;
            let free: QtFree = dll.sym("qt_free")?;
            let tts_default: QtTtsDefaultParams = dll.sym("qt_tts_default_params")?;
            let synthesize: QtSynthesize = dll.sym("qt_synthesize")?;
            let audio_free: QtAudioFree = dll.sym("qt_audio_free")?;
            let extract_voice: QtExtractVoiceRef = dll.sym("qt_extract_voice_ref")?;
            let voice_free: QtVoiceRefFree = dll.sym("qt_voice_ref_free")?;

            let model = engine_path(&paths.model)?;
            let codec = engine_path(&paths.codec)?;
            let lora = engine_path(&paths.lora)?;

            let mut ctx = ptr::null_mut();
            for device in ["CUDA0", "CPU"] {
                let device_c = CString::new(device)?;
                let mut params = std::mem::MaybeUninit::<InitParams>::uninit();
                init_default(params.as_mut_ptr());
                let mut params = params.assume_init();
                if params.abi_version != ABI_VERSION {
                    bail!("ABI mismatch: engine says {}", params.abi_version);
                }
                params.talker_path = model.as_ptr();
                params.codec_path = codec.as_ptr();
                params.use_fa = 1;
                params.device = device_c.as_ptr();
                params.lora_path = lora.as_ptr();
                params.lora_scale = 2.0;
                ctx = init(&mut params);
                if !ctx.is_null() {
                    eprintln!("[qwen] device {device}");
                    break;
                }
                let error = CStr::from_ptr(last_error()).to_string_lossy();
                eprintln!("[qwen] init {device} failed: {error}");
            }
            if ctx.is_null() {
                bail!("qt_init failed: {}", CStr::from_ptr(last_error()).to_string_lossy());
            }

            Ok(Self {
                _dll: dll,
                ctx,
                last_error,
                tts_default,
                synthesize,
                audio_free,
                extract_voice,
                voice_free,
                free,
            })
        }
    }

    pub fn voice_ref(&mut self, voice: &Voice) -> Result<VoiceRefData> {
        if self.ctx.is_null() {
            bail!("engine is not loaded");
        }
        let mut raw = VoiceRef::default();
        if !voice.samples.is_empty() {
            let rc = unsafe {
                (self.extract_voice)(
                    self.ctx,
                    voice.samples.as_ptr(),
                    voice.samples.len() as c_int,
                    &mut raw,
                )
            };
            if rc != 0 {
                bail!(
                    "extract_voice_ref: {}",
                    unsafe { CStr::from_ptr((self.last_error)()) }.to_string_lossy()
                );
            }
        }
        Ok(VoiceRefData {
            raw,
            text: voice.text.clone(),
            free: self.voice_free,
            _not_send: std::marker::PhantomData,
        })
    }

    pub fn synthesize(
        &mut self,
        text: &str,
        voice: Option<&VoiceRefData>,
        lang: &str,
        seed: i64,
        sampling: &Sampling,
    ) -> Result<(Vec<f32>, u32)> {
        if self.ctx.is_null() {
            bail!("engine is not loaded");
        }
        unsafe {
            let text_c = CString::new(text)?;
            let lang_c = CString::new(lang)?;
            let ref_text_c = CString::new(
                voice.map(|v| v.text.as_str()).unwrap_or_default(),
            )?;

            let mut params = std::mem::MaybeUninit::<TtsParams>::uninit();
            (self.tts_default)(params.as_mut_ptr());
            let mut params = params.assume_init();
            params.text = text_c.as_ptr();
            params.lang = lang_c.as_ptr();
            params.seed = seed;
            params.max_new_tokens = (2048)
                .max((text.chars().count() as f32 * 1.5 + 300.0) as i32)
                .min(3900);
            params.temperature = sampling.temperature;
            params.top_k = sampling.top_k;
            params.top_p = sampling.top_p;
            if let Some(penalty) = sampling.repetition_penalty {
                params.repetition_penalty = penalty;
            }
            params.subtalker_temperature = sampling.subtalker_temperature;
            params.subtalker_top_k = sampling.subtalker_top_k;
            params.subtalker_top_p = sampling.subtalker_top_p;
            if let Some(voice) = voice {
                let raw = &voice.raw;
                if raw.ref_spk_dim > 0 {
                    params.ref_spk_emb = raw.ref_spk_emb;
                    params.ref_spk_dim = raw.ref_spk_dim;
                    params.ref_codes = raw.ref_codes;
                    params.ref_T = raw.ref_T;
                    params.ref_text = ref_text_c.as_ptr();
                }
            }

            let mut audio = Audio {
                samples: ptr::null_mut(),
                n_samples: 0,
                sample_rate: 0,
                channels: 0,
            };
            let rc = (self.synthesize)(self.ctx, &mut params, &mut audio);
            if rc != 0 {
                (self.audio_free)(&mut audio);
                bail!(
                    "qt_synthesize ({rc}): {}",
                    CStr::from_ptr((self.last_error)()).to_string_lossy()
                );
            }
            if audio.samples.is_null() || audio.n_samples <= 0 {
                (self.audio_free)(&mut audio);
                bail!("empty synthesis");
            }
            let samples =
                std::slice::from_raw_parts(audio.samples, audio.n_samples as usize).to_vec();
            let rate = u32::try_from(audio.sample_rate).unwrap_or(SAMPLE_RATE);
            (self.audio_free)(&mut audio);
            Ok((samples, rate))
        }
    }
}

impl Drop for QwenEngine {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            unsafe {
                (self.free)(self.ctx);
            }
            self.ctx = ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampling_defaults_are_lowered_for_stable_timbre() {
        let sampling = Sampling::default();
        assert_eq!(sampling.temperature, DEFAULT_TEMPERATURE);
        assert_eq!(sampling.subtalker_temperature, DEFAULT_TEMPERATURE);
        assert_eq!(DEFAULT_TEMPERATURE, 0.6);
        assert_eq!(sampling.top_k, DEFAULT_TOP_K);
        assert_eq!(sampling.top_p, DEFAULT_TOP_P);
        assert_eq!(sampling.subtalker_top_k, DEFAULT_TOP_K);
        assert_eq!(sampling.subtalker_top_p, DEFAULT_TOP_P);
    }

    #[test]
    fn engine_paths_are_ascii_for_non_ascii_directories() {
        let dir = std::env::temp_dir().join("ru-reader-проверка-пути");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.gguf");
        std::fs::write(&path, b"test").unwrap();
        if let Ok(short) = engine_path(&path) {
            let text = short.to_string_lossy();
            assert!(text.is_ascii());
            assert_eq!(
                std::fs::canonicalize(Path::new(text.as_ref())).unwrap(),
                std::fs::canonicalize(&path).unwrap()
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
