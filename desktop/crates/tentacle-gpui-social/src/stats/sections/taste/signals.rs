//! « Vos avis » : les avis comptés du profil de goût (notes et leur moyenne, coups de cœur, j'aime,
//! « pas pour moi », acteurs aimés, favoris), puis la part d'animés dès 5 %.
use gpui::{Div, FontWeight, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::{t, theme};

const SIGNALS: [&str; 6] = ["ratings", "superlikes", "likes", "dislikes", "likedPeople", "favorites"];

fn chip(count: Option<f64>, label: String, tail: Option<String>) -> Div {
    let p = theme::palette();
    let mut chip = div()
        .flex()
        .gap(px(4.0))
        .px(px(12.0))
        .py(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_1)
        .border_1()
        .border_color(p.border_subtle)
        .text_size(px(14.0));
    if let Some(count) = count {
        chip = chip.child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(count.to_string()),
        );
    }
    chip = chip.child(div().text_color(p.text_secondary).child(label));
    if let Some(tail) = tail {
        chip = chip.child(div().text_color(p.text_tertiary).child(format!("· {tail}")));
    }
    chip
}

pub(super) fn signals(taste: &Value) -> Option<Div> {
    let p = theme::palette();
    let signals = &taste["signals"];
    let mut chips: Vec<Div> = SIGNALS
        .iter()
        .filter_map(|key| {
            let count = signals[*key].as_f64().filter(|count| *count > 0.0)?;
            let label = t!(&format!("stats:signal_{key}"), count = count);
            let average = (*key == "ratings")
                .then(|| signals["ratingAverage"].as_f64())
                .flatten()
                .map(|average| t!("stats:signalAverage", average = format!("{average:.1}")));
            Some(chip(Some(count), label, average))
        })
        .collect();
    let anime = taste["animeShare"].as_f64().unwrap_or(0.0);
    if anime >= 0.05 {
        chips.push(chip(
            None,
            t!("stats:tasteAnime", share = super::super::distributions::percent(anime)),
            None,
        ));
    }
    (!chips.is_empty()).then(|| {
        div()
            .mt(px(8.0))
            .child(
                div()
                    .mb(px(8.0))
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(t!("stats:signalsTitle")),
            )
            .child(div().flex().flex_wrap().gap(px(8.0)).children(chips))
    })
}
