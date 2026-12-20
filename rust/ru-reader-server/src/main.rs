use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use ru_reader_core::config;
use ru_reader_core::engine::{Engine, Settings};
use ru_reader_core::platform;
use ru_reader_core::server;

fn main() -> Result<()> {
    let mut port_override: Option<u16> = None;
    let mut hotkey_override: Option<String> = None;
    let mut no_hotkey = false;
    let mut say: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => port_override = args.next().and_then(|value| value.parse().ok()),
            "--hotkey" => hotkey_override = args.next(),
            "--no-hotkey" => no_hotkey = true,
            "--say" => say = args.next(),
            "--help" | "-h" => {
                println!(
                    "ru-reader-server [--port N] [--hotkey COMBO] [--no-hotkey] [--say TEXT]\n\
                     \n\
                     HTTP API: http://127.0.0.1:{}/",
                    config::DEFAULT_PORT
                );
                return Ok(());
            }
            other => eprintln!("[server] unknown argument: {other}"),
        }
    }

    if let Err(error) = config::install_default_voice() {
        eprintln!("[server] default voice not installed: {error:#}");
    }
    let cfg = config::load_server();
    let port = port_override.unwrap_or(cfg.port);
    let settings = Settings::load(&cfg);
    eprintln!(
        "[server] voice={:?} speed={:.2} max_run={} stream={} pause_trim={}",
        settings.voice,
        settings.speed,
        settings.max_run_chars,
        settings.stream_chars,
        settings.pauses.enabled
    );
    let engine = Arc::new(Engine::spawn(settings));

    if let Some(text) = say {
        engine.speak(&text, "cli");
        let started = Instant::now();
        let mut seen_busy = false;
        while started.elapsed() < Duration::from_secs(180) {
            thread::sleep(Duration::from_millis(250));
            let busy = engine.state.busy.load(Ordering::SeqCst);
            let playing = engine.state.playing.load(Ordering::SeqCst);
            seen_busy |= busy || playing;
            if seen_busy && !busy && !playing {
                break;
            }
            if !seen_busy && started.elapsed() > Duration::from_secs(30) {
                break;
            }
        }
        if let Some(error) = engine.state.error.lock().unwrap().clone() {
            eprintln!("[server] error: {error}");
        }
        return Ok(());
    }

    server::start(engine.clone(), port)?;
    eprintln!("[server] listening on http://127.0.0.1:{port}/");

    if !no_hotkey {
        let hotkey = hotkey_override.unwrap_or_else(|| cfg.hotkey.clone());
        let (tx, rx) = channel();
        match platform::register_hotkey(&hotkey, tx) {
            Ok(()) => {
                eprintln!("[server] hotkey: {hotkey}");
                engine.set_hotkey(&hotkey);
                let engine = engine.clone();
                thread::Builder::new()
                    .name("hotkey-actions".into())
                    .spawn(move || {
                        for () in rx {
                            eprintln!("[server] hotkey pressed");
                            engine.toggle();
                        }
                    })
                    .ok();
            }
            Err(error) => eprintln!("[server] hotkey disabled: {error}"),
        }
    }

    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}
