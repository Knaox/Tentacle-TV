//! Les morceaux de la boîte d'import : son titre, une ligne de texte, ce qu'Octave a compris du collé (`hint`
//! d'`ImportForm`), la rangée des boutons, « Fermer ».

use gpui::{AnyElement, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650};

pub(super) fn heading(text: String) -> AnyElement {
    let p = theme::palette();
    div()
        .font_family(FONT_DISPLAY)
        .font_weight(WEIGHT_650)
        .text_size(px(18.0))
        .text_color(p.text_primary)
        .child(text)
        .into_any_element()
}

pub(super) fn line(text: String, tone: gpui::Rgba) -> AnyElement {
    div()
        .text_sm()
        .line_height(px(22.0))
        .text_color(tone)
        .child(text)
        .into_any_element()
}

/// Ce qu'Octave a compris du collé (`hint` d'`ImportForm`).
pub(super) fn hint(pasted: &Value) -> (String, gpui::Rgba) {
    let p = theme::palette();
    let source = |pasted: &Value| {
        t!(&format!(
            "musicImport:source.{}",
            pasted["source"].as_str().unwrap_or("text")
        ))
    };
    match pasted["kind"].as_str() {
        Some("url") if pasted["readable"] == true => {
            let key = if pasted["album"] == true {
                "musicImport:recognizedAlbum"
            } else {
                "musicImport:recognized"
            };
            (t!(key, source = source(pasted)), p.text_primary)
        }
        Some("url") if pasted["source"] == "tentacle" => (t!("musicImport:notRecognized"), p.status_warning_fg),
        Some("url") => (t!("musicImport:needsExtension"), p.status_warning_fg),
        Some("unknownUrl") => (t!("musicImport:notRecognized"), p.status_warning_fg),
        Some("text") => (
            t!(
                "musicImport:recognizedText",
                count = pasted["lines"].as_u64().unwrap_or(0)
            ),
            p.text_primary,
        ),
        _ => (t!("musicImport:sources"), p.text_tertiary),
    }
}

pub(super) fn buttons(children: Vec<AnyElement>) -> AnyElement {
    div()
        .mt_5()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap_2()
        .children(children)
        .into_any_element()
}

pub(super) fn close_button() -> AnyElement {
    Button::new("octave-import-close", t!("musicImport:close"))
        .variant(ButtonVariant::Soft)
        .on_click(|_, _, cx| modal::close(cx))
        .into_any_element()
}
