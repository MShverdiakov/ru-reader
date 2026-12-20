#![forbid(unsafe_code)]

mod api;
mod pages;
mod shell;
mod theme;

use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use rune::{App, AppHandle, AppSpec, ColorScheme, El, Tx};
use serde_json::{Value, json};

use crate::api::{Health, Pauses, Voice};
use crate::theme::Tone;

const W: f32 = theme::WINDOW.0;
const H: f32 = theme::WINDOW.1;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const SAMPLE_TEXT: &str = "Привет! Это ru-reader. Выделите текст в любом приложении и нажмите горячую клавишу — я прочитаю его вслух.";
const TOAST_FOR: Duration = Duration::from_millis(2600);
const SCHEMES: [(ColorScheme, &str, &str); 3] = [
    (ColorScheme::System, "auto", "системная"),
    (ColorScheme::Light, "light", "светлая"),
    (ColorScheme::Dark, "dark", "тёмная"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Read,
    Voices,
    Pauses,
    Service,
}

pub const PAGES: [Page; 4] = [Page::Read, Page::Voices, Page::Pauses, Page::Service];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::Read => "Чтение",
            Page::Voices => "Голоса",
            Page::Pauses => "Паузы",
            Page::Service => "Сервис",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Page::Read => "Выделите текст в любом приложении и нажмите горячую клавишу.",
            Page::Voices => "Клон звучит как образец: 3–15 секунд речи и дословный текст.",
            Page::Pauses => "Сколько тишины оставлять после знаков.",
            Page::Service => "Живёт в фоне: читает по горячей клавише и переживает закрытие панели.",
        }
    }

    fn icon(self) -> &'static rune::Icon {
        use rune_theme_opencode::icons;
        match self {
            Page::Read => &icons::OUTLINE_WAVE_AUDIO,
            Page::Voices => &icons::WAVEFORM,
            Page::Pauses => &icons::SLIDERS,
            Page::Service => &icons::SERVER,
        }
    }
}

fn parse_scheme(id: &str) -> ColorScheme {
    SCHEMES.iter().find(|(_, name, _)| *name == id).map_or(ColorScheme::System, |(scheme, ..)| *scheme)
}

fn scheme_info(scheme: ColorScheme) -> (&'static str, &'static str) {
    SCHEMES
        .iter()
        .find(|(value, ..)| *value == scheme)
        .map_or(("auto", "системная"), |(_, id, label)| (*id, *label))
}

pub fn scheme_label(scheme: ColorScheme) -> &'static str {
    scheme_info(scheme).1
}

fn app_data() -> PathBuf {
    std::env::var("APPDATA").map(PathBuf::from).unwrap_or_default().join("ru-reader")
}

fn load_prefs() -> ColorScheme {
    std::fs::read_to_string(app_data().join("panel.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value["theme"].as_str().map(parse_scheme))
        .unwrap_or_default()
}

fn save_prefs(scheme: ColorScheme) {
    let path = app_data().join("panel.json");
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(path, json!({ "theme": scheme_info(scheme).0 }).to_string());
}

#[derive(Clone, Default)]
pub struct State {
    pub handle: Option<AppHandle<State>>,
    pub online: bool,
    pub health: Health,
    pub config: Option<api::Config>,
    pub voices: Vec<Voice>,
    pub cache: Option<(u64, u64)>,
    pub page: Page,
    pub toast: Option<(String, Instant)>,
    pub appearance: ColorScheme,
    pub speed_held: bool,
    pub pause_held: bool,
}

impl State {
    fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now() + TOAST_FOR));
    }

    fn warn_offline(&mut self, what: &str) -> bool {
        if self.online {
            return false;
        }
        self.toast(format!("{what}: сервис не запущен"));
        true
    }

    fn send(&mut self, path: &'static str, body: Value, refused: &str, done: &str) {
        if self.warn_offline(refused) {
            return;
        }
        api::post(path, body);
        self.toast(done);
    }

    pub fn cycle_appearance(&mut self, tx: &mut Tx) {
        self.appearance = match self.appearance {
            ColorScheme::System => ColorScheme::Light,
            ColorScheme::Light => ColorScheme::Dark,
            ColorScheme::Dark => ColorScheme::System,
        };
        tx.set_color_scheme(self.appearance);
        if let Some(handle) = &self.handle {
            handle.set_color_scheme(self.appearance);
        }
        save_prefs(self.appearance);
    }

    pub fn speak_selection(&mut self) {
        self.send("/speak_selection", json!({}), "Не прочитать", "Читаю выделенное…");
    }

    pub fn speak_sample(&mut self) {
        self.send("/speak", json!({ "text": SAMPLE_TEXT }), "Не прочитать", "Пример голоса…");
    }

    pub fn stop(&mut self) {
        self.send("/stop", json!({}), "Не остановить", "Остановлено");
    }

    pub fn speed(&self) -> f32 {
        self.config.as_ref().map_or(1.0, |c| c.speed)
    }

    pub fn set_speed(&mut self, value: f32, done: bool) {
        let speed = (value.clamp(0.5, 2.0) * 100.0).round() / 100.0;
        if let Some(config) = &mut self.config {
            config.speed = speed;
        }
        self.speed_held = !done;
        if done {
            api::set_speed(speed);
        }
    }

    pub fn pauses(&self) -> Pauses {
        self.config.as_ref().map_or(Pauses::default(), |c| c.pauses)
    }

    pub fn set_pause(&mut self, key: &str, value: u32, done: bool) {
        if let Some(config) = &mut self.config {
            config.pauses.set_field(key, value);
        }
        self.pause_held = !done;
        if done {
            api::set_pause(key, value);
        }
    }

    pub fn toggle_pauses(&mut self) {
        let enabled = !self.pauses().enabled;
        if let Some(config) = &mut self.config {
            config.pauses.enabled = enabled;
        }
        api::set_pauses_enabled(enabled);
        self.toast(if enabled { "Паузы подрезаются" } else { "Длину пауз решает модель" });
    }

    pub fn reset_pauses(&mut self) {
        let pauses = Pauses::default();
        if let Some(config) = &mut self.config {
            config.pauses = pauses;
        }
        api::set_pauses(&pauses);
        self.toast("Паузы сброшены");
    }

    pub fn choose_voice(&mut self, index: usize) {
        let Some(voice) = self.voices.get(index).cloned() else { return };
        self.health.voice = voice.id.clone();
        api::set_voice(&voice.id);
        self.toast(format!("Голос: {}", voice.name));
    }

    pub fn voice_label(&self, id: &str) -> String {
        self.voices
            .iter()
            .find(|voice| voice.id == id)
            .map(|voice| voice.name.clone())
            .unwrap_or_else(|| id.strip_prefix("clone:").unwrap_or(id).replace('-', " "))
    }

    pub fn clear_cache(&mut self) {
        if self.warn_offline("Не очистить") {
            return;
        }
        let _ = api::call("DELETE", "/cache", None, 2500);
        self.cache = Some((0, 0));
        self.toast("Кэш очищен");
    }

    pub fn open_voices_folder(&mut self) {
        let folder = app_data().join("voices");
        let _ = std::fs::create_dir_all(&folder);
        #[cfg(windows)]
        let _ = Command::new("explorer.exe").arg(&folder).spawn();
        #[cfg(not(windows))]
        let _ = folder;
    }

    pub fn status(&self) -> (Tone, &'static str) {
        match (self.online, self.health.playing, self.health.loaded, self.health.busy) {
            (false, ..) => (Tone::Neutral, "офлайн"),
            (_, true, ..) => (Tone::Warn, "говорит"),
            (_, _, false, _) => (Tone::Info, "загружается"),
            (_, _, _, true) => (Tone::Info, "синтез"),
            _ => (Tone::Ok, "готов"),
        }
    }

    pub fn status_detail(&self) -> (&'static str, String) {
        let heading = match (self.online, self.health.playing, self.health.loaded) {
            (false, ..) => "Сервис не запущен",
            (_, true, _) => "Сервис читает вслух",
            (_, _, false) => "Модель загружается",
            _ => "Сервис работает",
        };
        let rtf = if self.health.rtf > 0.0 { format!(" · RTF {:.2}", self.health.rtf) } else { String::new() };
        let sub = match (self.online, self.health.error.as_str()) {
            (false, _) => "Горячая клавиша не работает, пока сервис остановлен.".to_owned(),
            (_, "") => format!("{} · {:.2}×{rtf}", self.voice_label(&self.health.voice), self.speed()),
            (_, error) => error.to_owned(),
        };
        (heading, sub)
    }

    pub fn page_body(&self, p: theme::Paint) -> Vec<El> {
        match self.page {
            Page::Read => pages::reading(p, self),
            Page::Voices => pages::voices(p, self),
            Page::Pauses => pages::pauses(p, self),
            Page::Service => pages::service(p, self),
        }
    }

    pub fn toast_text(&self) -> Option<String> {
        self.toast.as_ref().filter(|(_, until)| Instant::now() < *until).map(|(text, _)| text.clone())
    }

    pub fn start_service(&mut self) {
        self.toast(if spawn_server() {
            "Запускаю сервис…"
        } else {
            "Не удалось запустить ru-reader-server.exe — соберите rust/ru-reader-server"
        });
    }

    pub fn restart_service(&mut self) {
        if self.warn_offline("Не перезапустить") {
            return;
        }
        self.online = false;
        api::post("/shutdown", json!({}));
        let handle = self.handle.clone();
        self.toast("Перезапускаю сервис…");
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(900));
            spawn_server();
            if let Some(handle) = handle {
                handle.wake();
            }
        });
    }

    pub fn stop_service(&mut self) {
        self.send("/shutdown", json!({}), "Не остановить", "Сервис останавливается…");
        self.online = false;
    }
}

fn spawn_server() -> bool {
    let Some(path) = server_path() else { return false };
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.spawn().is_ok()
}

fn server_path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("RU_READER_SERVER") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Some(path);
        }
    }
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        roots.push(exe.parent().map(PathBuf::from).unwrap_or_default());
    }
    roots.push(std::env::current_dir().unwrap_or_default());
    for mut root in roots {
        for _ in 0..5 {
            for candidate in ["ru-reader-server.exe", "rust/target/release/ru-reader-server.exe"] {
                let path = root.join(candidate);
                if path.exists() {
                    return Some(path);
                }
            }
            if !root.pop() {
                break;
            }
        }
    }
    None
}

fn poll(handle: AppHandle<State>) {
    thread::spawn(move || {
        let mut tick = 0u32;
        loop {
            let full = tick % 5 == 0;
            let snapshot = api::poll(full);
            let cache = full.then(api::cache).flatten();
            let handle = handle.clone();
            handle.update_if(move |state: &mut State, _| {
                let mut changed = false;
                if let Some(health) = snapshot.health {
                    state.online = true;
                    state.health = health;
                    changed = true;
                } else if state.online {
                    state.online = false;
                    state.health.playing = false;
                    state.health.busy = false;
                    changed = true;
                }
                if let Some(config) = snapshot.config {
                    if state.config.is_none() || !state.speed_held && !state.pause_held {
                        state.config = Some(config);
                        changed = true;
                    }
                }
                if let Some(voices) = snapshot.voices {
                    if voices != state.voices {
                        state.voices = voices;
                        changed = true;
                    }
                }
                if let Some(cache) = cache {
                    if state.cache != Some(cache) {
                        state.cache = Some(cache);
                        changed = true;
                    }
                }
                changed
            });
            tick = tick.wrapping_add(1);
            thread::sleep(Duration::from_millis(1600));
        }
    });
}

fn scene_ready(state: &mut State) {
    state.online = true;
    state.health = Health {
        loaded: true,
        status: "готово".into(),
        voice: "clone:рассказчик".into(),
        hotkey: "caps+r".into(),
        rtf: 0.18,
        version: VERSION.into(),
        ..Health::default()
    };
    state.voices = vec![
        Voice { id: "clone:рассказчик".into(), name: "Рассказчик".into(), seconds: 11.2, has_en: true },
        Voice { id: "clone:диктор".into(), name: "Диктор".into(), seconds: 9.8, has_en: false },
        Voice { id: "clone:мой голос".into(), name: "Мой голос".into(), seconds: 12.4, has_en: false },
    ];
    state.config = Some(api::Config { speed: 1.25, pauses: Pauses::default() });
    state.cache = Some((128, 412_000_000));
    state.appearance = ColorScheme::Light;
}

fn scene_page(state: &mut State, page: Page) {
    scene_ready(state);
    state.page = page;
}

fn scene_offline(state: &mut State) {
    *state = State { appearance: ColorScheme::Light, ..State::default() };
    state.toast("Сервис не запущен");
}

fn main() {
    let _ = rune::set_app_icon(theme::ICON);
    let spec = AppSpec::<State> {
        scenes: &[
            ("ready", scene_ready),
            ("dark", |s| {
                scene_ready(s);
                s.appearance = ColorScheme::Dark;
            }),
            ("offline", scene_offline),
            ("pauses", |s| scene_page(s, Page::Pauses)),
            ("voices", |s| scene_page(s, Page::Voices)),
            ("service", |s| scene_page(s, Page::Service)),
        ],
        min_size: Some(theme::MIN_WINDOW),
        fonts: rune_theme_opencode::FONTS,
        families: rune_theme_opencode::FAMILIES,
        ..AppSpec::new("ru-reader", (W, H), State::default, shell::view)
    };
    let appearance = std::env::var("RU_READER_THEME").ok().map(|value| parse_scheme(&value)).unwrap_or_else(load_prefs);
    let app = App::new(spec).color_scheme(appearance);
    let handle = app.handle();
    let initial = handle.clone();
    let poll_handle = handle.clone();
    app.init(move || {
        State {
            handle: Some(initial),
            appearance,
            page: initial_page(),
            ..State::default()
        }
    })
    .on_ready(move |_| poll(poll_handle.clone()))
    .run();
}

fn initial_page() -> Page {
    match std::env::var("RU_READER_PAGE").as_deref() {
        Ok("voices") => Page::Voices,
        Ok("pauses") => Page::Pauses,
        Ok("service") => Page::Service,
        _ => Page::Read,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime() -> Runtime<State> {
        Runtime::new(State::default(), shell::view, (W, H), Env::new(false, 1.0))
    }

    #[test]
    fn the_sidebar_switches_pages() {
        let mut rt = runtime();
        rt.update(|state, _| scene_ready(state));
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Read);
        let (x, y) = rt.find("nav-Голоса").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Voices);
    }

    #[test]
    fn choosing_a_voice_updates_the_current_one() {
        let mut rt = runtime();
        rt.update(|state, _| scene_page(state, Page::Voices));
        rt.frame(0.0);
        let (x, y) = rt.find("voice-1").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.health.voice, "clone:диктор");
    }

    #[test]
    fn the_pause_switch_flips() {
        let mut rt = runtime();
        rt.update(|state, _| scene_page(state, Page::Pauses));
        rt.frame(0.0);
        assert!(rt.state.pauses().enabled);
        let (x, y) = rt.find("pauses-toggle").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(!rt.state.pauses().enabled);
    }

    #[test]
    fn the_theme_row_cycles_system_light_dark() {
        let mut rt = runtime();
        rt.frame(0.0);
        assert_eq!(rt.state.appearance, ColorScheme::System);
        for expected in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::System] {
            let (x, y) = rt.find("theme").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
            assert_eq!(rt.state.appearance, expected);
        }
    }

    #[test]
    fn hotkeys_are_prettified() {
        assert_eq!(api::pretty_hotkey("caps+r"), "Caps + R");
        assert_eq!(api::pretty_hotkey("ctrl+alt+r"), "Ctrl + Alt + R");
        assert_eq!(api::pretty_hotkey("ctrl+shift+f9"), "Ctrl + Shift + F9");
        assert_eq!(api::key_parts("rctrl+alt+del"), ["Right Ctrl", "Alt", "DEL"]);
    }
}
