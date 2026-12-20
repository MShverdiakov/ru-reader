use std::time::Duration;

use serde_json::{Value, json};

pub const DEFAULT_HOTKEY: &str = "ctrl+alt+r";

pub fn api_base() -> String {
    let port = std::env::var("RU_READER_PORT").ok().and_then(|p| p.parse::<u16>().ok());
    format!("http://127.0.0.1:{}", port.unwrap_or(43120))
}

pub fn call(method: &str, path: &str, body: Option<&Value>, timeout_ms: u64) -> Option<Value> {
    let mut request = ureq::request(method, &format!("{}{path}", api_base()))
        .timeout(Duration::from_millis(timeout_ms));
    if body.is_some() {
        request = request.set("Content-Type", "application/json");
    }
    let response = match body {
        Some(value) => request.send_string(&value.to_string()),
        None => request.call(),
    }
    .ok()?;
    serde_json::from_str(&response.into_string().ok()?).ok()
}

fn get(path: &str, timeout_ms: u64) -> Option<Value> {
    call("GET", path, None, timeout_ms)
}

pub fn post(path: &str, body: Value) {
    let _ = call("POST", path, Some(&body), 2500);
}

fn config(value: Value) {
    post("/config", value);
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub health: Option<Health>,
    pub config: Option<Config>,
    pub voices: Option<Vec<Voice>>,
}

#[derive(Clone, Default)]
pub struct Health {
    pub loaded: bool,
    pub busy: bool,
    pub playing: bool,
    pub status: String,
    pub error: String,
    pub voice: String,
    pub hotkey: String,
    pub rtf: f32,
    pub version: String,
    pub done: u64,
    pub total: u64,
}

#[derive(Clone)]
pub struct Config {
    pub speed: f32,
    pub pauses: Pauses,
}

#[derive(Clone, Copy)]
pub struct Pauses {
    pub enabled: bool,
    pub comma: u32,
    pub sentence: u32,
    pub paragraph: u32,
    pub em_dash: u32,
    pub paren: u32,
}

impl Default for Pauses {
    fn default() -> Self {
        Pauses { enabled: true, comma: 120, sentence: 350, paragraph: 500, em_dash: 200, paren: 350 }
    }
}

impl Pauses {
    fn entries(&self) -> [(&'static str, u32); 5] {
        [
            ("comma_target_ms", self.comma),
            ("sentence_target_ms", self.sentence),
            ("paragraph_target_ms", self.paragraph),
            ("em_dash_ms", self.em_dash),
            ("paren_ms", self.paren),
        ]
    }

    fn slot(&mut self, key: &str) -> Option<&mut u32> {
        Some(match key {
            "comma_target_ms" => &mut self.comma,
            "sentence_target_ms" => &mut self.sentence,
            "paragraph_target_ms" => &mut self.paragraph,
            "em_dash_ms" => &mut self.em_dash,
            "paren_ms" => &mut self.paren,
            _ => return None,
        })
    }

    pub fn field(&self, key: &str) -> u32 {
        self.entries().iter().find(|(name, _)| *name == key).map_or(0, |(_, value)| *value)
    }

    pub fn set_field(&mut self, key: &str, value: u32) {
        if let Some(slot) = self.slot(key) {
            *slot = value;
        }
    }

    pub fn value(&self) -> Value {
        let mut value = json!({ "enabled": self.enabled });
        for (key, ms) in self.entries() {
            value[key] = ms.into();
        }
        value
    }
}

#[derive(Clone, PartialEq)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub seconds: f64,
    pub has_en: bool,
}

pub fn poll(include_voices: bool) -> Snapshot {
    Snapshot {
        health: get("/health", 900).map(|v| parse_health(&v)),
        config: get("/config", 900).and_then(|v| parse_config(&v)),
        voices: include_voices.then(|| get("/voices", 1500).map(|v| parse_voices(&v)).unwrap_or_default()),
    }
}

pub fn cache() -> Option<(u64, u64)> {
    let value = get("/cache", 1500)?;
    Some((value["files"].as_u64()?, value["bytes"].as_u64()?))
}

fn parse_health(v: &Value) -> Health {
    let flag = |key: &str| v[key].as_bool().unwrap_or(false);
    let text = |key: &str| v[key].as_str().unwrap_or("").to_owned();
    Health {
        loaded: flag("loaded"),
        busy: flag("busy"),
        playing: flag("playing"),
        status: text("status"),
        error: text("error"),
        voice: text("voice"),
        hotkey: text("hotkey"),
        rtf: v["rtf"].as_f64().unwrap_or(0.0) as f32,
        version: text("version"),
        done: v["progress"]["done"].as_u64().unwrap_or(0),
        total: v["progress"]["total"].as_u64().unwrap_or(0),
    }
}

fn parse_config(v: &Value) -> Option<Config> {
    let settings = &v["settings"];
    let p = &settings["pauses"];
    let mut pauses = Pauses::default();
    for (key, _) in pauses.entries() {
        if let Some(ms) = p[key].as_u64() {
            pauses.set_field(key, ms as u32);
        }
    }
    pauses.enabled = p["enabled"].as_bool().unwrap_or(true);
    Some(Config { speed: settings["speed"].as_f64()? as f32, pauses })
}

fn parse_voices(v: &Value) -> Vec<Voice> {
    v["voices"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| Voice {
                    id: item["id"].as_str().unwrap_or("").to_owned(),
                    name: item["name"].as_str().unwrap_or("").to_owned(),
                    seconds: item["duration_sec"].as_f64().unwrap_or(0.0),
                    has_en: item["has_en"].as_bool().unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn set_speed(speed: f32) {
    config(json!({ "speed": speed }));
}

pub fn set_voice(id: &str) {
    config(json!({ "voice": id }));
}

pub fn set_pause(key: &str, value: u32) {
    config(json!({ "pauses": { key: value } }));
}

pub fn set_pauses_enabled(enabled: bool) {
    config(json!({ "pauses": { "enabled": enabled } }));
}

pub fn set_pauses(pauses: &Pauses) {
    config(json!({ "pauses": pauses.value() }));
}

pub fn key_parts(spec: &str) -> Vec<String> {
    let names = [
        ("caps", "Caps"),
        ("ctrl", "Ctrl"),
        ("alt", "Alt"),
        ("shift", "Shift"),
        ("rctrl", "Right Ctrl"),
        ("lctrl", "Ctrl"),
        ("win", "Win"),
    ];
    let spec = if spec.is_empty() { DEFAULT_HOTKEY } else { spec };
    spec.split('+')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let key = part.trim().to_ascii_lowercase();
            names
                .iter()
                .find(|(from, _)| *from == key)
                .map_or_else(|| key.to_uppercase(), |(_, to)| (*to).to_owned())
        })
        .collect()
}

pub fn pretty_hotkey(spec: &str) -> String {
    key_parts(spec).join(" + ")
}
