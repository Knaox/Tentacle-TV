//! LES MOTS à gauche de la pile : le titre étroit, les faits, pourquoi il est là (la source, la raison, dans la
//! bibliothèque ou non, la note), et son synopsis, toujours lisible — Espace ou I le déplie en entier.
use gpui::{Div, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::cards::markers::star_ink;
use tentacle_gpui_kit::components::{Tone, tag, title};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, icon};

use super::card::{facts_of, number, text, title_of};
use crate::home::scene::words::rating;

/// Le synopsis replié tient en tant de lignes, de 24.
const LINES: usize = 5;

/// La source, la note et la présence, en étiquettes.
fn marks(card: &Value) -> Div {
    let p = theme::palette();
    let source = text(card, "source").filter(|source| source != "taste").map(|source| {
        i18n::tr(if source == "popular" {
            "swipe:sourcePopular"
        } else {
            "swipe:sourceExplore"
        })
    });
    let library = text(card, "jellyfinItemId").is_some();
    let here = if library {
        "swipe:inLibrary"
    } else {
        "swipe:notInLibrary"
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .children(source.map(|source| tag(source, Tone::Key)))
        .child(tag(i18n::tr(here), if library { Tone::Success } else { Tone::Neutral }))
        .children(number(card, "voteAverage").filter(|note| *note > 0.0).map(|note| {
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_650)
                .text_color(p.text_secondary)
                .child(icon(Icon::StarFill, px(13.0), star_ink()))
                .child(rating(note))
        }))
}

/// La colonne ; `room` : sa largeur, `verso` : ce que le moteur en dit dans la langue (`None` : en route).
pub(super) fn words(card: &Value, verso: Option<&Value>, unfolded: bool, room: f32) -> Div {
    let p = theme::palette();
    let overview = verso.and_then(|verso| text(verso, "overview"));
    let overview = match (verso, overview) {
        (_, Some(overview)) => Some(overview),
        (Some(_), None) => Some(i18n::tr("swipe:noOverview")),
        // Sa place, le temps qu'il arrive : rien ne saute sous le titre.
        (None, None) => None,
    };
    let reason = text(card, "reason").map(|title| i18n::tr_with("swipe:reason", &[("title", title)]));
    div()
        .w_full()
        .children(reason.map(|reason| {
            div()
                .mb(px(12.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_650)
                .text_color(p.accent)
                .child(reason)
        }))
        .child(
            title(title_of(card, verso), TitleSize::D1)
                .max_width(px(room))
                .lines(3)
                .color(p.text_primary),
        )
        .child(
            div()
                .my(px(14.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_secondary)
                .child(facts_of(card, verso)),
        )
        .child(marks(card))
        .child(
            div()
                .mt(px(14.0))
                .max_w(px(430.0))
                .min_h(px(48.0))
                .text_size(px(15.0))
                .line_height(px(24.0))
                .text_color(p.text_secondary)
                .when(!unfolded, |text| text.line_clamp(LINES).text_ellipsis())
                .children(overview),
        )
}
