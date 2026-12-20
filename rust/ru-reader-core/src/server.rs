use std::io::Read;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;

use anyhow::{Context, Result};
use serde_json::{json, Value};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::audio;
use crate::config;
use crate::engine::{Engine, Settings};
use crate::platform;

const OVERRIDE_KEYS: &str = "speed volume seed max_run_chars stream_chars temperature top_k top_p repetition_penalty subtalker_temperature subtalker_top_k subtalker_top_p";

pub fn start(engine: Arc<Engine>, port: u16) -> Result<()> {
    let server = Server::http(("127.0.0.1", port))
        .map_err(|error| anyhow::anyhow!("cannot bind 127.0.0.1:{port}: {error}"))?;
    thread::Builder::new()
        .name("http".into())
        .spawn(move || {
            for request in server.incoming_requests() {
                let engine = engine.clone();
                let _ = thread::Builder::new()
                    .name("http-req".into())
                    .spawn(move || handle_request(engine, request));
            }
        })
        .context("spawn http thread")?;
    Ok(())
}

fn respond(request: Request, status: u32, value: Value) {
    let mut response = Response::from_string(value.to_string()).with_status_code(status);
    for (name, value) in [
        ("Content-Type", "application/json; charset=utf-8"),
        ("Access-Control-Allow-Origin", "*"),
        ("Access-Control-Allow-Headers", "Content-Type"),
        ("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS"),
        ("Cache-Control", "no-store"),
    ] {
        if let Ok(header) = Header::from_bytes(name, value) {
            response.add_header(header);
        }
    }
    let _ = request.respond(response);
}

fn fail(request: Request, status: u32, error: impl Into<String>) {
    respond(request, status, json!({"ok": false, "error": error.into()}));
}

fn body_of(request: &mut Request) -> String {
    let mut body = String::new();
    let _ = request
        .as_reader()
        .take(4 * 1024 * 1024)
        .read_to_string(&mut body);
    body
}

fn health(engine: &Engine) -> Value {
    let state = &engine.state;
    let server = config::load_server();
    let hotkey = state.hotkey.lock().unwrap().clone();
    json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "engine": "qwen",
        "loaded": state.loaded.load(Ordering::SeqCst),
        "busy": state.busy.load(Ordering::SeqCst),
        "playing": state.playing.load(Ordering::SeqCst),
        "voice": state.voice.lock().unwrap().clone(),
        "status": state.status.lock().unwrap().clone(),
        "error": state.error.lock().unwrap().clone(),
        "rtf": f32::from_bits(state.rtf.load(Ordering::SeqCst)),
        "hotkey": if hotkey.is_empty() { server.hotkey } else { hotkey },
        "port": server.port,
        "progress": {
            "done": state.done.load(Ordering::SeqCst),
            "total": state.total.load(Ordering::SeqCst),
        },
    })
}

fn settings_json(settings: &Settings) -> Value {
    json!({
        "voice": settings.voice,
        "speed": settings.speed,
        "volume": settings.volume,
        "seed": settings.seed,
        "max_run_chars": settings.max_run_chars,
        "stream_chars": settings.stream_chars,
        "pauses": settings.pauses.to_value(),
    })
}

fn update_config(engine: &Engine, request: Request, value: Value) {
    let mut server = config::load_server();
    let mut restart = Vec::new();
    if let Some(voice) = value.get("voice").and_then(Value::as_str) {
        if !voice.trim().is_empty() && config::voice_dir(voice).is_none() {
            return fail(request, 400, format!("voice not found: {voice}"));
        }
        server.voice = voice.to_string();
    }
    if let Some(hotkey) = value.get("hotkey").and_then(Value::as_str) {
        if hotkey != server.hotkey {
            server.hotkey = hotkey.to_string();
            restart.push("hotkey");
        }
    }
    if let Some(port) = value.get("port").and_then(Value::as_u64) {
        if port as u16 != server.port {
            server.port = port as u16;
            restart.push("port");
        }
    }
    if let Some(seed) = value.get("seed").and_then(Value::as_i64) {
        server.seed = seed;
    }

    let mut over = server.settings.clone().unwrap_or_else(|| json!({}));
    if !over.is_object() {
        over = json!({});
    }
    let mut pauses = engine.settings().pauses.to_value();
    for key in OVERRIDE_KEYS.split_whitespace() {
        if let Some(item) = value.get(key) {
            over[key] = item.clone();
        }
    }
    if let Some(incoming) = value.get("pauses").and_then(Value::as_object) {
        if let Some(target) = pauses.as_object_mut() {
            target.extend(incoming.clone());
        }
        over["pauses"] = pauses;
    }
    server.settings = Some(over);

    if let Err(error) = config::save_server(&server) {
        return fail(request, 500, format!("{error:#}"));
    }
    let effective = Settings::load(&server);
    engine.update_settings(effective.clone());
    respond(
        request,
        200,
        json!({
            "ok": true,
            "settings": settings_json(&effective),
            "restart_required": restart,
        }),
    );
}

fn handle_request(engine: Arc<Engine>, mut request: Request) {
    let method = request.method().clone();
    let url = request.url();
    let path = url.split('?').next().unwrap_or("").to_string();

    if method == Method::Options {
        return respond(request, 204, json!({}));
    }
    match (&method, path.as_str()) {
        (Method::Get, "/") => {
            respond(request, 200, json!({"service": "ru-reader", "api": "v1"}));
        }
        (Method::Get, "/health") | (Method::Get, "/state") => {
            respond(request, 200, health(&engine));
        }
        (Method::Get, "/voices") => {
            let voices: Vec<Value> = config::list_voices()
                .into_iter()
                .map(|voice| {
                    let (duration, transcript, has_en) = voice_details(&voice.directory);
                    json!({
                        "id": voice.id,
                        "name": voice.name,
                        "dir": voice.directory,
                        "duration_sec": duration,
                        "transcript": transcript,
                        "has_en": has_en,
                    })
                })
                .collect();
            respond(request, 200, json!({"ok": true, "voices": voices}));
        }
        (Method::Get, "/cache") => {
            let entries = audio::cache_entries(&config::cache_dir());
            let bytes: u64 = entries.iter().map(|entry| entry.size).sum();
            respond(request, 200, json!({"ok": true, "files": entries.len(), "bytes": bytes}));
        }
        (Method::Delete, "/cache") => {
            let removed = audio::cache_entries(&config::cache_dir())
                .into_iter()
                .filter(|entry| std::fs::remove_file(&entry.path).is_ok())
                .count();
            respond(request, 200, json!({"ok": true, "removed": removed}));
        }
        (Method::Get, "/config") => {
            let server = config::load_server();
            respond(
                request,
                200,
                json!({
                    "ok": true,
                    "server": {
                        "port": server.port,
                        "hotkey": server.hotkey,
                        "seed": server.seed,
                    },
                    "settings": settings_json(&engine.settings()),
                }),
            );
        }
        (Method::Post, "/config") => {
            let body = body_of(&mut request);
            match serde_json::from_str::<Value>(&body) {
                Ok(value) => update_config(&engine, request, value),
                Err(error) => fail(request, 400, error.to_string()),
            }
        }
        (Method::Post, "/speak") => {
            let value: Value = serde_json::from_str(&body_of(&mut request)).unwrap_or_else(|_| json!({}));
            let text = value.get("text").and_then(Value::as_str).unwrap_or_default();
            if text.trim().is_empty() {
                return fail(request, 400, "text is empty");
            }
            let source = value.get("source").and_then(Value::as_str).unwrap_or("api");
            engine.speak(text, source);
            respond(request, 202, json!({"ok": true, "status": "queued"}));
        }
        (Method::Post, "/speak_selection") => {
            engine.speak_selection();
            respond(request, 202, json!({"ok": true, "status": "queued"}));
        }
        (Method::Post, "/stop") => {
            engine.stop();
            respond(request, 200, json!({"ok": true}));
        }
        (Method::Post, "/toggle") => {
            engine.toggle();
            respond(request, 200, json!({"ok": true}));
        }
        (Method::Get, "/selection") => {
            let text = platform::read_selection().unwrap_or_default();
            respond(request, 200, json!({"ok": true, "text": text}));
        }
        (Method::Post, "/shutdown") => {
            engine.shutdown();
            respond(request, 200, json!({"ok": true}));
            thread::spawn(|| {
                thread::sleep(std::time::Duration::from_millis(150));
                std::process::exit(0);
            });
        }
        _ => fail(request, 404, format!("no route: {method} {path}")),
    }
}

fn voice_details(directory: &std::path::Path) -> (f64, String, bool) {
    let duration = hound::WavReader::open(directory.join("reference.wav"))
        .ok()
        .map(|reader| reader.duration() as f64 / reader.spec().sample_rate.max(1) as f64)
        .unwrap_or(0.0);
    let transcript = std::fs::read_to_string(directory.join("reference.txt"))
        .unwrap_or_default()
        .trim()
        .chars()
        .take(120)
        .collect();
    (duration, transcript, directory.join("reference.en.wav").exists())
}
