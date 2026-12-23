//! L'HABILLAGE d'« Affiner » — `SwipeHeader` (la phrase, les compteurs), `SwipeControls` (un
//! bouton rond et son libellé), `SwipeShortcutsLegend`, et la largeur de la carte (`CARD_WIDTH`).
use gpui::{Div, Rgba, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::RefinePage;

/// Les teintes de Tailwind que la référence écrit en dur (emerald-400, fuchsia-300, rose-400).
pub const LIKE: u32 = 0x34D399;
pub const SUPER: u32 = 0xF0ABFC;
pub const NOPE: u32 = 0xFB7185;

/// `CARD_WIDTH` : `max(13rem, min(22rem, 86vw, (100dvh − chrome) × 2/3))` ; la place de
/// l'habillage est de 24rem (30rem sans clé TMDB : l'avis prend sa place).
pub fn card_width(window: &Window, tmdb: bool) -> f32 {
    let viewport = window.viewport_size();
    // `100dvh` de CEF : la fenêtre ENTIÈRE (le bandeau des feux passe par-dessus la page).
    let height = f32::from(viewport.height);
    let chrome = if tmdb { 384.0 } else { 480.0 };
    (((height - chrome) * 2.0 / 3.0)
        .min(352.0)
        .min(f32::from(tentacle_gpui_kit::page::width(window)) * 0.86))
    .max(208.0)
}

pub fn header(page: &RefinePage) -> Div {
    let p = theme::palette();
    let counts = page.deck.counts;
    // `title={label}` (H-6) : « 3 j'aime », « 1 coup de cœur », « 2 refus ».
    let chip = |id: &'static str, key: &'static str, glyph: Icon, ink: Rgba, n: f64| {
        div()
            .id(id)
            .tooltip(tentacle_gpui_kit::components::tip(i18n::tr_with(
                key,
                &[("count", (n as i64).to_string())],
            )))
            .flex()
            .items_center()
            .gap(px(6.0))
            .px(px(12.0))
            .py(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .border_1()
            .border_color(p.border_subtle)
            .bg(p.fill_subtle)
            .text_size(px(14.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .child(icon(glyph, px(14.0), ink))
            .child((n as i64).to_string())
    };
    div()
        .w_full()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .max_w(px(576.0))
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("swipe:subtitle")),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .gap(px(8.0))
                .child(chip(
                    "refine.count.like",
                    "swipe:countLike",
                    Icon::HeartFill,
                    theme::hex(LIKE),
                    counts.like,
                ))
                .child(chip(
                    "refine.count.super",
                    "swipe:countSuper",
                    Icon::StarFill,
                    theme::hex(SUPER),
                    counts.superlike,
                ))
                .child(chip(
                    "refine.count.dislike",
                    "swipe:countDislike",
                    Icon::XBold,
                    theme::hex(NOPE),
                    counts.dislike,
                )),
        )
}

/// Un bouton rond de la barre, et son libellé dessous.
pub fn control(
    id: &'static str,
    label: String,
    glyph: Icon,
    large: bool,
    ink: Rgba,
    enabled: bool,
) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let side = if large { 56.0 } else { 44.0 };
    let round = div()
        .size(px(side))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL);
    let round = if id == "refine.superlike" {
        round.bg(theme::cta_brand_gradient()).shadow(theme::elev_2())
    } else {
        round
            .border_1()
            .border_color(p.border_subtle)
            .bg(p.surface_2)
            .hover(move |style| style.bg(p.surface_3))
    };
    // `title={key === "undo" ? t("undo") : label}` (H-6).
    let title = if id == "refine.undo" {
        i18n::tr("swipe:undo")
    } else {
        label.clone()
    };
    div()
        .id(id)
        .tooltip(tentacle_gpui_kit::components::tip(title))
        .children(bench::probe(id))
        .w(px(76.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .when(!enabled, |control| control.opacity(0.4))
        .when(enabled, |control| control.cursor_pointer())
        .child(round.child(icon(glyph, px(if large { 26.0 } else { 20.0 }), ink)))
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_tertiary)
                .child(label),
        )
}

pub fn legend() -> Div {
    let p = theme::palette();
    let keys = [
        ("←".to_owned(), "swipe:keyLeft"),
        ("→".to_owned(), "swipe:keyRight"),
        ("↑".to_owned(), "swipe:keyUp"),
        ("↓".to_owned(), "swipe:keyDown"),
        ("Z".to_owned(), "swipe:keyUndo"),
        (i18n::tr("swipe:keySpace"), "swipe:keyInfo"),
    ];
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_x(px(16.0))
        .gap_y(px(6.0))
        .children(keys.into_iter().map(|(key, label)| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(
                    div()
                        .min_w(px(25.6))
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(p.border_subtle)
                        .bg(p.fill_subtle)
                        .text_center()
                        .text_size(px(11.2))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(key),
                )
                .child(i18n::tr(label))
        }))
}
