//! UNE SECTION de la fiche (`.sec`) : son titre en D3, ce qui le suit, puis son contenu aux marges de la
//! page.
use gpui::{Div, IntoElement, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme;

use super::geometry::{PAD_LEFT, PAD_RIGHT};

/// L'écart entre deux sections.
pub const GAP: f32 = 56.0;

/// L'en-tête seul.
pub fn header(name: String, hint: Option<String>) -> Div {
    let p = theme::palette();
    div()
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .mb(px(18.0))
        .flex()
        .items_baseline()
        .gap(px(14.0))
        .text_color(p.text_primary)
        .child(div().flex_none().max_w_full().child(title(name, TitleSize::D3)))
        .children(hint.map(|hint| {
            div()
                .min_w_0()
                .truncate()
                .text_size(px(15.0))
                .line_height(px(22.5))
                .text_color(p.text_tertiary)
                .child(hint)
        }))
}

/// Une section entière.
pub fn section(name: String, hint: Option<String>, body: impl IntoElement) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .child(header(name, hint))
        .child(framed(body))
}

/// Un contenu aux marges de la page.
pub fn framed(body: impl IntoElement) -> Div {
    div().w_full().pl(px(PAD_LEFT)).pr(px(PAD_RIGHT)).child(body)
}
