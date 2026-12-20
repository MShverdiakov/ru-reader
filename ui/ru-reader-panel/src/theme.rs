use std::sync::OnceLock;

use rune::{Color, El, Pixels, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, Radius, StateColors};
use rune_theme_opencode::icons;

pub const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

pub const S1: f32 = 8.0;
pub const S2: f32 = 12.0;
pub const S3: f32 = 16.0;
pub const S4: f32 = 20.0;
pub const S5: f32 = 24.0;
pub const S6: f32 = 32.0;

pub const WINDOW: (f32, f32) = (940.0, 720.0);
pub const MIN_WINDOW: (f32, f32) = (880.0, 640.0);
pub const SIDEBAR_W: f32 = 232.0;
pub const PAGE_PX: f32 = 28.0;
pub const ROW_H: f32 = 52.0;
pub const ROW_RADIUS: f32 = 14.0;
pub const CARD_RADIUS: f32 = 20.0;

const RADII: Radius = Radius { xs: 4.0, sm: 8.0, md: 12.0, lg: 16.0, xl: 20.0 };

fn kit(dark: bool) -> &'static Kit {
    static KITS: [OnceLock<Kit>; 2] = [OnceLock::new(), OnceLock::new()];
    KITS[dark as usize].get_or_init(|| {
        let mut kit = rune_theme_opencode::kit(dark).clone();
        kit.radius = RADII;
        kit
    })
}

#[derive(Clone, Copy)]
pub struct Paint {
    pub k: &'static Kit,
    pub hair: f32,
    pub dark: bool,
}

impl Paint {
    pub fn new(dark: bool, scale: f32) -> Self {
        Paint { k: kit(dark), hair: 1.0 / scale.max(1.0), dark }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Ok,
    Warn,
    Danger,
    Info,
}

impl Tone {
    fn colors(self, k: &Kit) -> StateColors {
        let c = &k.c;
        match self {
            Tone::Neutral => StateColors { bg: c.layer_02, fg: c.text_muted, border: c.border_muted, icon: c.icon_muted },
            Tone::Ok => c.success,
            Tone::Warn => c.warning,
            Tone::Danger => c.danger,
            Tone::Info => c.info,
        }
    }
}

pub fn title(p: Paint, value: &str) -> El {
    text(value).font(TextStyle::new(24.0, 650.0).lh(30.0)).color(p.k.c.text_base)
}

pub fn heading(p: Paint, value: &str) -> El {
    text(value).font(TextStyle::new(16.0, 600.0).lh(22.0)).color(p.k.c.text_base)
}

pub fn body(p: Paint, value: &str) -> El {
    text(value).font(TextStyle::new(14.0, 460.0).lh(20.0)).color(p.k.c.text_base)
}

pub fn kit_ui_medium() -> TextStyle {
    TextStyle::new(13.0, 530.0).lh(20.0)
}

pub fn dot(colour: Color, size: f32) -> El {
    el().size(size, size).radius(size / 2.0).fill(colour).a11y_hidden()
}

pub fn card(p: Paint, key: &str, inset: f32) -> El {
    let base = col()
        .key(key)
        .w_full()
        .padding(inset)
        .gap(S1)
        .fill(p.k.c.bg_base)
        .radius(CARD_RADIUS);
    p.k.elevate(base, &p.k.elevation.raised)
}

pub fn tile(p: Paint, key: &str, interactive: bool) -> El {
    tile_sized(p, key, interactive, ROW_H)
}

pub fn tile_sized(p: Paint, key: &str, interactive: bool, min_h: f32) -> El {
    let base = row()
        .key(key)
        .w_full()
        .min_h(min_h)
        .px(S3)
        .py(10.0)
        .gaps(S3, S5)
        .center_y()
        .flex_wrap()
        .radius(ROW_RADIUS);
    if interactive { p.k.interactive(base).cursor(rune::Cursor::Pointer) } else { base }
}

pub fn section_action(p: Paint, key: &str, heading_text: &str, caption: Option<&str>, action: Option<El>, content: El) -> El {
    let mut copy = col()
        .key("copy")
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(text(heading_text).font(p.k.ty.ui_medium).color(p.k.c.text_base));
    if let Some(caption) = caption {
        copy = copy.child(text(caption).font(p.k.ty.small).color(p.k.c.text_faint).wrap());
    }
    let mut head = row().key(format!("{key}-head")).w_full().gap(S3).center_y().px(S2).child(copy);
    if let Some(action) = action {
        head = head.child(action);
    }
    col().key(key).w_full().gap(S2).child(head).child(content)
}

pub fn section(p: Paint, key: &str, heading_text: &str, caption: Option<&str>, content: El) -> El {
    section_action(p, key, heading_text, caption, None, content)
}

pub fn chip(p: Paint, key: &str, value: &str, tone: Tone) -> El {
    let c = tone.colors(p.k);
    row()
        .key(key)
        .role("status")
        .h(26.0)
        .px(S3)
        .gap(6.0)
        .center()
        .radius(13.0)
        .fill(c.bg)
        .child(dot(c.icon, 6.0))
        .child(text(value).font(p.k.ty.small_medium).color(c.fg))
}

fn key_cap(p: Paint, value: &str) -> El {
    row()
        .h(30.0)
        .px(10.0)
        .center()
        .radius(10.0)
        .fill(p.k.c.bg_base)
        .border(p.hair, p.k.c.border_base)
        .child(text(value).font(TextStyle::new(13.0, 600.0)).color(p.k.c.text_base))
}

pub fn hotkey_caps(p: Paint, key: &str, spec: &str) -> El {
    let mut track = row().key(key).h(40.0).px(4.0).gap(4.0).center().radius(20.0).fill(p.k.c.layer_02);
    for (index, part) in crate::api::key_parts(spec).iter().enumerate() {
        if index > 0 {
            track = track.child(text("+").font(p.k.ty.small_medium).color(p.k.c.text_faint));
        }
        track = track.child(key_cap(p, part));
    }
    track
}

pub fn logo() -> El {
    thread_local! {
        static LOGO: Pixels = {
            let image = rune::image::png_rgba8(ICON).expect("assets/icon.png");
            let pixels = Pixels::new();
            pixels.set(image.width(), image.height(), image.into_raw());
            pixels
        };
    }
    LOGO.with(|pixels| el().key("mark").size(40.0, 40.0).radius(13.0).pixels(pixels))
}

pub fn chevron(p: Paint) -> El {
    icon(&icons::CHEVRON_RIGHT, 14.0).color(p.k.c.icon_faint).a11y_hidden()
}

pub fn value(p: Paint, text_value: &str) -> El {
    text(text_value).font(kit_ui_medium()).color(p.k.c.text_base)
}
