use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 43120;
pub const DEFAULT_HOTKEY: &str = "ctrl+alt+r";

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
        config.voice = list_voices()
            .first()
            .map(|voice| voice.id.clone())
            .unwrap_or_default();
    }
    config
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
