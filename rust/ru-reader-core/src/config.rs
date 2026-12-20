use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 43120;
pub const DEFAULT_HOTKEY: &str = "caps+r";
pub const DEFAULT_SPEED: f32 = 1.2;
pub const DEFAULT_VOICE_DIR: &str = "айдар";
pub const DEFAULT_VOICE: &str = "clone:айдар";

const DEFAULT_VOICE_FILES: [(&str, &[u8]); 5] = [
    ("meta.json", include_bytes!("data/aydar/meta.json")),
    ("reference.en.txt", include_bytes!("data/aydar/reference.en.txt")),
    ("reference.en.wav", include_bytes!("data/aydar/reference.en.wav")),
    ("reference.txt", include_bytes!("data/aydar/reference.txt")),
    ("reference.wav", include_bytes!("data/aydar/reference.wav")),
];

pub fn appdata() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn local_appdata() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn voices_dir() -> PathBuf {
    appdata().join("ru-reader").join("voices")
}

pub fn server_dir() -> PathBuf {
    appdata().join("ru-reader-rs")
}

pub fn cache_dir() -> PathBuf {
    local_appdata().join("ru-reader-rs").join("cache")
}

pub fn server_config_path() -> PathBuf {
    server_dir().join("server.json")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub port: u16,
    pub voice: String,
    pub hotkey: String,
    pub seed: i64,
    pub settings: Option<serde_json::Value>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            voice: String::new(),
            hotkey: DEFAULT_HOTKEY.to_string(),
            seed: 42,
            settings: None,
        }
    }
}

pub fn load_server() -> ServerConfig {
    let mut config = std::fs::read_to_string(server_config_path())
        .ok()
        .and_then(|text| serde_json::from_str::<ServerConfig>(&text).ok())
        .unwrap_or_default();
    if config.voice.is_empty() {
        config.voice = default_voice(&list_voices());
    }
    config
}

pub fn install_default_voice() -> Result<bool> {
    install_default_voice_into(&voices_dir())
}

fn install_default_voice_into(voices: &Path) -> Result<bool> {
    if voices.exists() {
        return Ok(false);
    }
    let directory = voices.join(DEFAULT_VOICE_DIR);
    std::fs::create_dir_all(&directory)
        .with_context(|| format!("create {}", directory.display()))?;
    for (name, bytes) in DEFAULT_VOICE_FILES {
        std::fs::write(directory.join(name), bytes)?;
    }
    Ok(true)
}

fn default_voice(voices: &[VoiceItem]) -> String {
    voices
        .iter()
        .map(|voice| voice.id.as_str())
        .find(|id| id == &DEFAULT_VOICE)
        .or_else(|| voices.first().map(|voice| voice.id.as_str()))
        .unwrap_or_default()
        .to_string()
}

pub fn save_server(config: &ServerConfig) -> Result<()> {
    let directory = server_dir();
    std::fs::create_dir_all(&directory)
        .with_context(|| format!("create {}", directory.display()))?;
    std::fs::write(
        server_config_path(),
        serde_json::to_string_pretty(config)?,
    )?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct VoiceItem {
    pub id: String,
    pub name: String,
    pub directory: PathBuf,
}

pub fn list_voices() -> Vec<VoiceItem> {
    let mut voices = Vec::new();
    for entry in std::fs::read_dir(voices_dir())
        .into_iter()
        .flatten()
        .flatten()
    {
        let directory = entry.path();
        if !directory.is_dir() || !directory.join("reference.wav").exists() {
            continue;
        }
        let slug = directory
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let name = std::fs::read_to_string(directory.join("meta.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|value| {
                value
                    .get("name")
                    .and_then(|value| value.as_str())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| slug.clone());
        voices.push(VoiceItem {
            id: format!("clone:{slug}"),
            name,
            directory,
        });
    }
    voices.sort_by_key(|voice| voice.name.to_lowercase());
    voices
}

pub fn voice_dir(id: &str) -> Option<PathBuf> {
    let slug = id.strip_prefix("clone:").unwrap_or(id);
    let directory = voices_dir().join(slug);
    (!slug.is_empty() && directory.exists()).then_some(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(id: &str) -> VoiceItem {
        VoiceItem {
            id: id.to_string(),
            name: String::new(),
            directory: PathBuf::new(),
        }
    }

    #[test]
    fn default_voice_prefers_the_shipped_one() {
        let voices = [voice("clone:образец"), voice(DEFAULT_VOICE)];
        assert_eq!(default_voice(&voices), DEFAULT_VOICE);
        assert_eq!(default_voice(&voices[..1]), "clone:образец");
        assert_eq!(default_voice(&[]), "");
    }

    #[test]
    fn default_voice_is_installed_only_into_a_new_voices_folder() {
        let root = std::env::temp_dir().join(format!("ru-reader-voices-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!root.exists());
        assert!(install_default_voice_into(&root).unwrap());
        for (name, bytes) in DEFAULT_VOICE_FILES {
            assert_eq!(
                std::fs::read(root.join(DEFAULT_VOICE_DIR).join(name)).unwrap(),
                bytes
            );
        }
        assert!(!install_default_voice_into(&root).unwrap());
        let _ = std::fs::remove_dir_all(&root);
    }
}
