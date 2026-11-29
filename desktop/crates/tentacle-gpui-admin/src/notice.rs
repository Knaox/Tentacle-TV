//! `AdminNotice` : l'encadré d'information (fond du ton, icône à sa teinte, titre, texte) — ou,
//! avec `notice_with`, un corps à soi (un texte et ses boutons).
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::{Icon, icon, theme};

use crate::kit::{Tone, tone_colors};

pub fn notice(tone: Tone, title: Option<String>, text: impl Into<String>) -> Div {
    let p = theme::palette();
    notice_with(
        tone,
        title,
        div().text_color(p.text_secondary).child(text.into()).into_any_element(),
    )
}

pub fn notice_with(tone: Tone, title: Option<String>, body: AnyElement) -> Div {
    let (fill, ink, _) = tone_colors(tone);
    let p = theme::palette();
    let glyph = match tone {
        Tone::Warning => Icon::Warning,
        Tone::Error => Icon::WarningCircle,
        Tone::Success => Icon::CheckCircle,
        _ => Icon::Info,
    };
    div()
        .flex()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .bg(fill)
        .p(px(16.0))
        .child(icon(glyph, px(18.0), ink).mt(px(1.0)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .when_some(title, |text, title| {
                    text.child(div().font_weight(FontWeight::SEMIBOLD).text_color(ink).child(title))
                })
                .child(body),
        )
}
