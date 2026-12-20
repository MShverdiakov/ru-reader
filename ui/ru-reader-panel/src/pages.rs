use std::ops::RangeInclusive;

use rune::{Align, El, col, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Slider, Switch};
use rune_theme_opencode::icons;

use crate::api::{self};
use crate::theme::{self as t, Paint, S1, S2, S3, S4, S5, S6};
use crate::{Page, State};

fn button(label: &str, variant: ButtonVariant, glyph: Option<&'static rune::Icon>, press: impl Fn(&mut State) + 'static) -> Button {
    let button = Button::new(label).variant(variant).on_press(press);
    match glyph {
        Some(glyph) => button.icon(glyph),
        None => button,
    }
}

pub fn reading(p: Paint, s: &State) -> Vec<El> {
    let k = p.k;
    let can = s.online;
    let hero = t::card(p, "hero", S5).child(
        row().gap(S5).flex_wrap()
            .child(col().key("hero-copy").grow(1.0).min_w(260.0).gap(S2)
                .child(t::heading(p, "Читать выделенное"))
                .child(text("Выделите текст в любом приложении и нажмите горячую клавишу. Панель можно закрыть — сервис продолжит работать.")
                    .font(k.ty.body).color(k.c.text_muted).wrap())
                .child(t::hotkey_caps(p, "hotkey", &s.health.hotkey)))
            .child(col().key("hero-actions").w(272.0).gap(S2)
                .child(button("Прочитать", ButtonVariant::Contrast, Some(&icons::OUTLINE_WAVE_AUDIO), |s| s.speak_selection())
                    .control_size(ControlSize::ExtraLarge).disabled(!can).build(k))
                .child(row().key("hero-secondary").gap(S2)
                    .child(button("Пример голоса", ButtonVariant::Neutral, None, |s| s.speak_sample()).expanded(true).disabled(!can).build(k))
                    .child(button("Стоп", ButtonVariant::Danger, Some(&icons::STOP), |s| s.stop()).expanded(true).disabled(!can).build(k)))),
    );

    let voice_card = t::card(p, "voice-card", S1)
        .child(link_tile(p, "voice-link", "Голос", Some(&s.voice_label(&s.health.voice)), Page::Voices))
        .child(slider_tile(p, "speed", "Скорость", s.speed(), 0.5..=2.0, 0.01, format!("{:.2}×", s.speed()), |s, value, done| s.set_speed(value, done)))
        .child(link_tile(p, "pauses-link", "Паузы", Some(if s.pauses().enabled { "подрезаются" } else { "решает модель" }), Page::Pauses));
    let mut content = vec![hero, t::section(
        p,
        "voice-section",
        "Голос и воспроизведение",
        Some("Клон звучит как образец записи. Темп не меняет высоту голоса."),
        voice_card,
    )];
    if !s.health.error.is_empty() {
        content.push(error_card(p, &s.health.error));
    }
    content
}

fn link_tile(p: Paint, key: &str, title_text: &str, value: Option<&str>, page: Page) -> El {
    let mut tile = t::tile(p, key, true)
        .label(title_text)
        .on_press(move |s: &mut State| s.page = page)
        .child(t::body(p, title_text).grow(1.0).min_w(0.0));
    if let Some(value) = value {
        tile = tile.child(t::value(p, value));
    }
    tile.child(t::chevron(p))
}

fn slider_tile(p: Paint, key: &'static str, label: &str, value: f32, range: RangeInclusive<f32>, step: f32, shown: String, change: impl Fn(&mut State, f32, bool) + 'static) -> El {
    let slider = Slider::new(key, value)
        .range(range)
        .step(step)
        .label(label)
        .hide_label()
        .value_text(shown.clone())
        .width(200.0)
        .on_change(change)
        .build(p.k);
    t::tile(p, key, false)
        .child(t::body(p, label).grow(1.0).min_w(0.0))
        .child(slider)
        .child(t::value(p, &shown).w(64.0).align(Align::End))
}

fn error_card(p: Paint, message: &str) -> El {
    let k = p.k;
    row()
        .key("error-card")
        .w_full()
        .min_h(48.0)
        .px(S3)
        .py(S2)
        .gap(S3)
        .center_y()
        .radius(t::ROW_RADIUS)
        .fill(k.c.danger.bg)
        .child(icon(&icons::INFO, 16.0).color(k.c.danger.icon))
        .child(text(message.to_owned()).font(k.ty.ui).color(k.c.danger.fg).wrap().grow(1.0).min_w(0.0))
}

pub fn voices(p: Paint, s: &State) -> Vec<El> {
    let k = p.k;
    let caption = Some("Клон — это биометрия: используйте только голоса, на которые есть согласие.");
    if s.voices.is_empty() {
        let empty = t::card(p, "voices-empty", S6).child(col().w_full().gap(S2).center()
            .child(avatar(p, "?"))
            .child(t::heading(p, "Голосов пока нет"))
            .child(text("Положите образец голоса в %APPDATA%\\ru-reader\\voices\\<имя>\\: reference.wav (3–15 секунд чистой речи) и reference.txt с дословным текстом. Клон появится здесь и в списке голосов.")
                .font(k.ty.ui).color(k.c.text_muted).wrap().w(440.0))
            .child(el().h(S1))
            .child(button("Открыть папку голосов", ButtonVariant::Neutral, Some(&icons::FOLDER), |s| s.open_voices_folder()).build(k)));
        return vec![t::section(p, "voices-section", "Клонированные голоса", caption, empty)];
    }
    let mut card = t::card(p, "voices-card", S1);
    for (index, voice) in s.voices.iter().enumerate() {
        card = card.child(voice_tile(p, index, voice, voice.id == s.health.voice));
    }
    let hint = text("Голоса лежат в %APPDATA%\\ru-reader\\voices. Чтобы добавить новый, положите туда папку с reference.wav и reference.txt.")
        .font(k.ty.small).color(k.c.text_faint).wrap();
    vec![
        t::section(p, "voices-section", "Клонированные голоса", caption, card),
        col().key("voices-hint").w_full().px(S2).child(hint),
    ]
}

fn voice_tile(p: Paint, index: usize, voice: &api::Voice, current: bool) -> El {
    let k = p.k;
    let initial: String = voice.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
    let meta = [
        Some("клон".to_owned()),
        (voice.seconds > 0.0).then(|| format!("{:.0} с", voice.seconds)),
        voice.has_en.then(|| "EN".to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    t::tile(p, &format!("voice-{index}"), true)
        .gaps(S3, S3)
        .on_press(move |s: &mut State| s.choose_voice(index))
        .child(avatar(p, &initial))
        .child(col().key("copy").grow(1.0).min_w(0.0).gap(1.0)
            .child(text(voice.name.clone()).font(k.ty.ui_medium).color(k.c.text_base).truncate())
            .child(text(meta).font(k.ty.small).color(k.c.text_faint).truncate()))
        .child(if current {
            el().key("current").w(24.0).h(24.0).radius(12.0).fill(k.c.success.bg)
                .child(el().w_full().h_full().center().child(icon(&icons::CHECK, 14.0).color(k.c.success.icon)))
        } else {
            el().key("free").size(24.0, 24.0)
        })
}

fn avatar(p: Paint, initial: &str) -> El {
    el()
        .key("avatar")
        .size(40.0, 40.0)
        .radius(14.0)
        .fill(p.k.c.layer_02)
        .child(el().w_full().h_full().center().child(text(initial).font(t::kit_ui_medium()).color(p.k.c.text_base)))
}

const PAUSE_ROWS: [(&str, &str, f32, f32); 5] = [
    ("comma_target_ms", "Запятая", 20.0, 400.0),
    ("sentence_target_ms", "Точка и тире", 50.0, 1000.0),
    ("paragraph_target_ms", "Абзац", 100.0, 1500.0),
    ("em_dash_ms", "Длинное тире «—»", 0.0, 1000.0),
    ("paren_ms", "Скобки", 0.0, 1000.0),
];

pub fn pauses(p: Paint, s: &State) -> Vec<El> {
    let pauses = s.pauses();
    let mut card = t::card(p, "pauses-card", S1).child(toggle_tile(
        p,
        "pauses-toggle",
        "Подрезать длинные паузы",
        "Тишины длиннее цели сжимаются до неё; короткие не трогаются.",
        pauses.enabled,
    ));
    for &(key, label, lo, hi) in &PAUSE_ROWS {
        let value = pauses.field(key);
        card = card.child(slider_tile(p, key, label, value as f32, lo..=hi, 10.0, format!("{value} мс"), move |s, value, done| {
            s.set_pause(key, value.round() as u32, done)
        }));
    }
    let reset = button("Сбросить", ButtonVariant::Neutral, None, |s| s.reset_pauses())
        .control_size(ControlSize::Small)
        .build(p.k);
    vec![t::section_action(
        p,
        "pauses-section",
        "Длительность пауз",
        Some("В миллисекундах: пауза длиннее цели сжимается до неё, короткие остаются."),
        Some(reset),
        card,
    )]
}

fn toggle_tile(p: Paint, key: &str, title_text: &str, caption: &str, on: bool) -> El {
    let k = p.k;
    let copy = col().key("copy").grow(1.0).min_w(0.0).gap(2.0)
        .child(text(title_text).font(k.ty.ui).color(k.c.text_base))
        .child(text(caption).font(k.ty.small).color(k.c.text_faint).wrap());
    t::tile(p, key, true)
        .role("switch")
        .checked(on)
        .on_press(|s: &mut State| s.toggle_pauses())
        .child(copy)
        .child(Switch::new(on).build(k).focusable(false).a11y_hidden())
}

pub fn service(p: Paint, s: &State) -> Vec<El> {
    let k = p.k;
    let (tone, chip) = s.status();
    let (title_text, sub) = s.status_detail();
    let status_card = t::card(p, "status-card", S5).child(
        row().key("status-row").w_full().gap(S4).flex_wrap()
            .child(col().key("status-copy").grow(1.0).min_w(220.0).gap(S1)
                .child(row().key("status-chip-wrap").child(t::chip(p, "status-chip", chip, tone)))
                .child(t::heading(p, title_text))
                .child(text(sub).font(k.ty.ui).color(k.c.text_muted).wrap()))
            .child(row().key("status-actions").gap(S2).children(service_buttons(p, s))),
    );

    let mut info_card = t::card(p, "info-card", S1)
        .child(info_tile(p, "Адрес", api::api_base().trim_start_matches("http://")))
        .child(info_tile(p, "Горячая клавиша", &api::pretty_hotkey(&s.health.hotkey)));
    if s.health.rtf > 0.0 {
        info_card = info_card.child(info_tile(p, "Скорость синтеза (RTF)", &format!("{:.2}", s.health.rtf)));
    }
    if s.health.total > 0 {
        info_card = info_card.child(info_tile(p, "Синтез", &format!("{} из {} частей", s.health.done, s.health.total)));
    }
    info_card = info_card.child(info_tile(p, "Версия", if s.health.version.is_empty() { "—" } else { &s.health.version }));

    let cache_text = match s.cache {
        Some((files, bytes)) => format!("{files} файлов · {}", human_bytes(bytes)),
        None => "—".into(),
    };
    let cache_card = t::card(p, "cache-card", S1).child(
        t::tile(p, "cache-row", false)
            .child(col().key("cache-copy").grow(1.0).min_w(0.0).gap(2.0)
                .child(t::body(p, "Кэш синтеза"))
                .child(text(cache_text).font(k.ty.small).color(k.c.text_faint)))
            .child(button("Очистить", ButtonVariant::Neutral, Some(&icons::TRASH), |s| s.clear_cache()).disabled(!s.online).build(k)),
    );
    vec![
        t::section(p, "service-section", "Состояние", None, status_card),
        t::section(p, "info-section", "Подключение", None, info_card),
        t::section(p, "cache-section", "Кэш", None, cache_card),
    ]
}

fn service_buttons(p: Paint, s: &State) -> Vec<El> {
    if !s.online {
        return vec![button("Запустить", ButtonVariant::Contrast, Some(&icons::OUTLINE_WAVE_AUDIO), |s| s.start_service()).build(p.k)];
    }
    vec![
        button("Перезапустить", ButtonVariant::Neutral, Some(&icons::REFRESH), |s| s.restart_service()).build(p.k),
        button("Остановить", ButtonVariant::Danger, Some(&icons::STOP), |s| s.stop_service()).build(p.k),
    ]
}

fn info_tile(p: Paint, label: &str, value: &str) -> El {
    t::tile_sized(p, label, false, 40.0)
        .child(t::body(p, label).grow(1.0).min_w(0.0))
        .child(t::value(p, value))
}

fn human_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} ГБ", bytes as f64 / 1e9)
    } else if bytes >= 1_000_000 {
        format!("{:.0} МБ", bytes as f64 / 1e6)
    } else {
        format!("{:.0} КБ", bytes as f64 / 1e3)
    }
}
