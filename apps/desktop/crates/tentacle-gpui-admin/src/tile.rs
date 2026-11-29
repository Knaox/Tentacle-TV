//! La tuile chiffrée (`StatTile.tsx`) : l'icône dans sa tuile de 36 au ton, l'étiquette, la valeur
//! (un tiret si elle manque), la ligne de contexte ; en attente, deux blocs.
use gpui::{Div, FontWeight, ParentElement, Rgba, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::components::{panel, skeleton};
use tentacle_gpui_kit::{Icon, icon, theme};

/// Les tons de `StatTile.tsx`, servis au fil des pages (santé, téléchargements).
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TileTone {
    Default,
    Success,
    Warning,
    Error,
    Brand,
}

fn tones(tone: TileTone) -> (Rgba, Rgba, Rgba) {
    let p = theme::palette();
    match tone {
        TileTone::Default => (p.fill_soft, p.text_secondary, p.text_primary),
        TileTone::Success => (p.status_success_bg, p.status_success_fg, p.text_primary),
        TileTone::Warning => (p.status_warning_bg, p.status_warning_fg, p.status_warning_fg),
        TileTone::Error => (p.status_error_bg, p.status_error_fg, p.status_error_fg),
        TileTone::Brand => (p.accent_soft, p.accent, p.text_primary),
    }
}

pub fn stat_tile(
    id: &'static str,
    label: String,
    value: Option<String>,
    hint: Option<String>,
    glyph: Icon,
    tone: TileTone,
    loading: bool,
) -> Div {
    tile(id, label, value, hint, glyph, tone, loading, false)
}

/// `stat_tile` dont la valeur est un MOT (`ServicesSummary` : `<span className="text-xl">`) : 20 / 28
/// dans la ligne de 32 du chiffre, à sa ligne de base.
pub fn word_tile(
    id: &'static str,
    label: String,
    value: Option<String>,
    hint: Option<String>,
    glyph: Icon,
    tone: TileTone,
    loading: bool,
) -> Div {
    tile(id, label, value, hint, glyph, tone, loading, true)
}

#[allow(clippy::too_many_arguments)]
fn tile(
    id: &'static str,
    label: String,
    value: Option<String>,
    hint: Option<String>,
    glyph: Icon,
    tone: TileTone,
    loading: bool,
    word: bool,
) -> Div {
    let p = theme::palette();
    let (fill, ink, value_ink) = tones(tone);
    let head = div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_MD)
                .bg(fill)
                .child(icon(glyph, px(18.0), ink)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(14.0))
                .line_height(px(19.25))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .child(label),
        );
    let body = if loading {
        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(skeleton((id, 0usize), px(64.0), px(32.0), theme::RADIUS_MD))
            .child(skeleton((id, 1usize), px(112.0), px(12.0), theme::RADIUS_XS))
    } else {
        // `num mt-3 font-display text-[2rem] font-[650] leading-none`, puis `mt-2 text-xs leading-snug`.
        // En colonne : des marges de bloc s'y fondraient (taffy), pas des marges de flex.
        div()
            .mt(px(12.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .font_family(theme::FONT_DISPLAY)
                    .text_size(px(32.0))
                    .line_height(px(32.0))
                    .font_weight(FontWeight(650.0))
                    .text_color(value_ink)
                    .when(word, |line| {
                        // La ligne garde ses 34 ; le mot (20 / 28) y tombe 8 plus bas, comme le web.
                        line.h(px(34.0)).pt(px(6.0)).child(
                            div()
                                .text_size(px(20.0))
                                .line_height(px(28.0))
                                .child(value.clone().unwrap_or_else(|| "—".to_owned())),
                        )
                    })
                    .when(!word, |line| line.child(value.unwrap_or_else(|| "—".to_owned()))),
            )
            .children(hint.map(|hint| {
                div()
                    .mt(px(8.0))
                    .text_size(px(12.0))
                    .line_height(px(16.5))
                    .text_color(p.text_tertiary)
                    .child(hint)
            }))
    };
    panel()
        .min_h(px(128.0))
        .flex()
        .flex_col()
        .p(px(16.0))
        .flex_1()
        .min_w_0()
        .child(head)
        .child(body)
}
