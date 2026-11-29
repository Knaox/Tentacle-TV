//! LE VERSO d'une carte d'« Affiner » (`SwipeInfoPanel.tsx`) : sur un voile noir à 88 %, le
//! titre, le format et le synopsis (deux lignes en attente tant qu'il n'est pas arrivé).
use gpui::{AnyElement, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};

use super::card::RADIUS;

fn white(alpha: f32) -> gpui::Rgba {
    theme::hex_alpha(0xFFFFFF, alpha)
}

fn black(alpha: f32) -> gpui::Rgba {
    theme::hex_alpha(0x000000, alpha)
}

/// Le verso : le titre, le format, le synopsis (ou ses lignes en attente).
pub fn verso(title: String, format: String, verso: Option<&Value>) -> AnyElement {
    let overview = verso
        .and_then(|verso| verso.get("overview"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let body = match (verso, overview) {
        (None, _) => div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(div().h(px(14.0)).w_full().rounded(px(4.0)).bg(white(0.1)))
            .child(div().h(px(14.0)).w(gpui::relative(0.9)).rounded(px(4.0)).bg(white(0.1))),
        (Some(_), Some(text)) if !text.is_empty() => div().child(text),
        (Some(_), _) => div().text_color(white(0.6)).child(i18n::tr("swipe:noOverview")),
    };
    div()
        .absolute()
        .inset_0()
        .rounded(px(RADIUS))
        .bg(black(0.88))
        .flex()
        .flex_col()
        .px(px(24.0))
        .pt(px(32.0))
        .pb(px(80.0))
        .text_color(white(1.0))
        .child(
            div()
                .text_size(px(20.0))
                .line_height(px(25.0))
                .font_weight(WEIGHT_BOLD)
                .child(title),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_size(px(14.0))
                .text_color(white(0.7))
                .child(format),
        )
        .child(
            div()
                .mt(px(16.0))
                .text_size(px(15.2))
                .line_height(px(24.7))
                .text_color(white(0.9))
                .child(body),
        )
        .into_any_element()
}
