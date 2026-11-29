//! Le reste de l'HABIT des vues (`look.rs`) : la pastille « media » d'un en-tête sombre, la méta en rangée avec
//! l'étoile de la note, les capitales espacées d'un surtitre.
use gpui::{Div, Rgba, SharedString, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewTone};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

use crate::look::named_icon;

/// Une pastille posée sur un fond SOMBRE d'image (`StateBadge` variante `media` : plaque presque noire, l'encre et
/// le filet de son état — les mêmes dans les deux thèmes).
pub fn badge_on_media(badge: &ViewBadge) -> Div {
    let hex = |v: u32| Rgba {
        r: ((v >> 16) & 0xff) as f32 / 255.0,
        g: ((v >> 8) & 0xff) as f32 / 255.0,
        b: (v & 0xff) as f32 / 255.0,
        a: 1.0,
    };
    let ink = match badge.tone {
        ViewTone::Brand => hex(0xC4B5FD),
        ViewTone::Info => hex(0x7DD3FC),
        ViewTone::Warning => hex(0xFCD34D),
        ViewTone::Success => hex(0x6EE7B7),
        ViewTone::Danger => hex(0xFCA5A5),
        ViewTone::Neutral => Rgba {
            a: 0.85,
            ..hex(0xFFFFFF)
        },
    };
    let glyph = named_icon(badge.icon.as_deref(), 14.0, ink).map(|glyph| glyph.flex_none());
    div()
        .h(px(28.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(Rgba {
            r: 9.0 / 255.0,
            g: 9.0 / 255.0,
            b: 13.0 / 255.0,
            a: 0.84,
        })
        .border_1()
        .border_color(Rgba { a: 0.45, ..ink })
        .text_color(ink)
        .text_size(px(12.0))
        .font_weight(theme::WEIGHT_BOLD)
        .children(glyph)
        .child(badge.label.clone())
}

/// Des capitales ESPACÉES (`tracking-[0.12em]` de la référence) : GPUI n'espace pas les lettres, et une
/// espace ultrafine glissée entre elles lui fait perdre les vraies espaces (« MEILLEURRÉSULTAT ») — chaque
/// lettre est donc posée seule, `spacing` points entre deux (une espace vaut un quart de cadratin).
pub fn tracked(text: &str, size: f32, spacing: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(spacing))
        .children(text.chars().map(move |c| {
            if c.is_whitespace() {
                div().w(px(size * 0.25))
            } else {
                div().child(SharedString::from(c.to_string()))
            }
        }))
}

/// La MÉTA d'un titre en rangée : les faits séparés d'un point médian, sauf la NOTE (« ★ 7.8 ») qui suit sans point,
/// son étoile à l'ambre de la note (« Film · 2021 ★ 7.8 » de la référence). La taille et l'encre viennent du parent.
pub fn meta_row(parts: &[String]) -> Option<Div> {
    if parts.is_empty() {
        return None;
    }
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.0));
    for (index, part) in parts.iter().enumerate() {
        match part.strip_prefix('★') {
            Some(rating) => {
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(icon(Icon::StarFill, px(13.0), theme::hex(0xF5C518)))
                        .child(rating.trim().to_owned()),
                );
            }
            None => {
                if index > 0 && !parts[index - 1].starts_with('★') {
                    row = row.child("·");
                }
                row = row.child(part.clone());
            }
        }
    }
    Some(row)
}
