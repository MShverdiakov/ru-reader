use rune::{ColorScheme, Cx, El, ScrollSpec, col, icon, row, text};
use rune_theme_opencode::icons;

use crate::theme::{self as t, Paint, S1, S2, S3, S4, S5, S6};
use crate::{PAGES, Page, State, VERSION, scheme_label};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.appearance {
        ColorScheme::System => cx.system_dark(),
        ColorScheme::Light => false,
        ColorScheme::Dark => true,
    };
    let p = Paint::new(dark, cx.env().scale);
    let k = p.k;

    let body = col()
        .key("body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(16.0)
        .child(col().w_full().pt(S1).pb(S6).px(t::PAGE_PX).gap(S5).children(s.page_body(p)));

    let panel = col()
        .key("panel")
        .role("main")
        .grow(1.0)
        .shrink()
        .mt(S3)
        .mr(S3)
        .mb(S3)
        .radius(t::CARD_RADIUS)
        .fill(k.c.bg_base)
        .border(p.hair, k.c.border_weak)
        .clip_soft(0.0)
        .child(header(p, s))
        .child(body);

    let window = row()
        .key("window")
        .role("none")
        .w_full()
        .h_full()
        .fill(k.c.bg_deep)
        .child(sidebar(p, s))
        .child(panel);

    rune_kit::root(window, s.toast_text().map(|message| toast(p, &message)))
}

fn header(p: Paint, s: &State) -> El {
    let k = p.k;
    let (tone, status) = s.status();
    row()
        .key("pane-header")
        .w_full()
        .h(92.0)
        .px(t::PAGE_PX)
        .pt(S3)
        .gap(S3)
        .center_y()
        .child(
            col()
                .key("titles")
                .grow(1.0)
                .min_w(0.0)
                .gap(S1)
                .child(t::title(p, s.page.title()).key("pane-title").role("heading").level(1))
                .child(text(s.page.subtitle()).font(k.ty.ui).color(k.c.text_muted).wrap()),
        )
        .child(t::chip(p, "status-chip", status, tone))
}

fn sidebar(p: Paint, s: &State) -> El {
    let k = p.k;
    let (dot_colour, status) = match (s.online, s.health.playing) {
        (false, _) => (k.c.danger.fg, "Сервис не запущен"),
        (true, true) => (k.c.warning.fg, "Сервис говорит"),
        (true, false) => (k.c.success.fg, "Сервис работает"),
    };
    let status_pill = row()
        .key("service-status")
        .w_full()
        .h(36.0)
        .px(S3)
        .gap(S2)
        .center_y()
        .radius(12.0)
        .cursor(rune::Cursor::Pointer)
        .on_press(|state: &mut State| state.page = Page::Service)
        .child(t::dot(dot_colour, 7.0))
        .child(text(status).font(k.ty.small_medium).color(k.c.text_muted).truncate());

    col()
        .key("sidebar")
        .role("navigation")
        .w(t::SIDEBAR_W)
        .h_full()
        .pt(S5)
        .pb(S4)
        .px(S3)
        .child(brand(p))
        .child(row().h(S5))
        .child(col().key("nav").w_full().gap(S1).children(PAGES.map(|page| nav_item(p, s, page))))
        .child(row().key("spacer").grow(1.0))
        .child(theme_row(p, s))
        .child(p.k.interactive(status_pill))
        .child(text(format!("Версия {VERSION}")).font(k.ty.small).color(k.c.text_faint).px(S2).mt(S2))
}

fn brand(p: Paint) -> El {
    let k = p.k;
    row()
        .key("brand")
        .w_full()
        .px(S1)
        .gap(S3)
        .center_y()
        .child(t::logo())
        .child(
            col()
                .key("brand-copy")
                .gap(1.0)
                .child(text("ru-reader").font(rune::TextStyle::new(15.0, 650.0).lh(20.0)).color(k.c.text_base))
                .child(text("панель управления").font(k.ty.small).color(k.c.text_faint)),
        )
}

fn nav_row(p: Paint, key: impl Into<String>, glyph: &'static rune::Icon, label: &str, selected: bool) -> El {
    let k = p.k;
    let item = row()
        .key(key)
        .role("listitem")
        .label(label)
        .w_full()
        .h(42.0)
        .px(S3)
        .gap(S3)
        .center_y()
        .radius(12.0)
        .fill(if selected { k.c.layer_02 } else { rune::Color::TRANSPARENT })
        .child(icon(glyph, 16.0).color(if selected { k.c.icon_base } else { k.c.icon_muted }).a11y_hidden())
        .child(text(label).font(if selected { k.ty.ui_medium } else { k.ty.ui }).color(if selected { k.c.text_base } else { k.c.text_muted }).grow(1.0).truncate());
    p.k.interactive(item).cursor(rune::Cursor::Pointer)
}

fn nav_item(p: Paint, s: &State, page: Page) -> El {
    nav_row(p, format!("nav-{}", page.title()), page.icon(), page.title(), s.page == page)
        .on_press(move |state: &mut State| state.page = page)
}

fn theme_row(p: Paint, s: &State) -> El {
    nav_row(p, "theme", &icons::APPEARANCE, "Тема", false)
        .child(text(scheme_label(s.appearance)).font(p.k.ty.small).color(p.k.c.text_faint))
        .on_press_tx(|state: &mut State, tx| state.cycle_appearance(tx))
}

fn toast(p: Paint, message: &str) -> El {
    let k = p.k;
    let pill = row()
        .key("toast")
        .role("status")
        .h(40.0)
        .px(S4)
        .radius(20.0)
        .fill(k.c.bg_inverse)
        .child(text(message).font(k.ty.ui_medium).color(k.c.text_inverse));
    let pill = k.elevate(pill, &k.elevation.floating);
    col()
        .key("toast-layer")
        .w_full()
        .h_full()
        .justify_end()
        .pb(S4)
        .pr(S4)
        .child(row().w_full().justify_end().child(pill))
}
