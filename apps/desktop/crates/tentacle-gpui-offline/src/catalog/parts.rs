//! Les morceaux de mise en page du catalogue de l'appareil : sections, grille, page vide.
use gpui::{AnyElement, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title as big_title};
use tentacle_gpui_kit::theme::TextScaleExt;
use tentacle_gpui_kit::{i18n, theme};

/// La clé d'une série dans l'adresse (`encodeURIComponent`).
pub(crate) fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

pub(super) fn grid_of(cells: Vec<AnyElement>) -> Div {
    div().flex().flex_wrap().gap_x(px(16.0)).gap_y(px(28.0)).children(cells)
}

/// Un titre de section (`RowHeader`) et son compte, puis le contenu.
pub(super) fn section(title: String, count: Option<usize>, content: Div) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(10.0))
                .text_color(p.text_primary)
                .child(div().flex_none().max_w_full().child(big_title(title, TitleSize::D3)))
                .children(count.map(|count| {
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.5))
                        .text_color(p.text_tertiary)
                        .child(count.to_string())
                })),
        )
        .child(content)
}

/// Rien de gardé : hors ligne la phrase du hors ligne, en ligne les pas pour garder un titre.
pub(super) fn empty(offline: bool) -> Div {
    let p = theme::palette();
    if !offline {
        return crate::pages::parts::empty_state();
    }
    div()
        .mt(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .text_center()
        .child(tentacle_gpui_kit::icons::icon(
            tentacle_gpui_kit::Icon::WifiSlash,
            px(26.0),
            p.text_secondary,
        ))
        .child(
            div()
                .text_scale(theme::HEADING_3)
                .text_color(p.text_primary)
                .child(i18n::tr("downloads:offlineEmptyTitle")),
        )
        .child(
            div()
                .max_w(px(460.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("downloads:offlineEmptyMessage")),
        )
}

/// `ProfileOfflineScreen` : une session de PROFIL n'a rien de gardé à elle.
pub(super) fn profile_empty() -> Div {
    let p = theme::palette();
    div()
        .mt(px(64.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .text_center()
        .child(
            div()
                .text_scale(theme::HEADING_3)
                .text_color(p.text_primary)
                .child(i18n::tr("downloads:offlineEmptyTitle")),
        )
        .child(
            div()
                .max_w(px(460.0))
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("profilePicker:session.offlineMessage")),
        )
}
