//! UNE CARTE de la pile — `SwipeCardFace.tsx`, `SwipeCardRecto.tsx`, `SwipeInfoPanel.tsx` :
//! l'affiche (rayon 28, filet blanc à 10 %, ombre portée), au recto la source et la note en haut,
//! le titre, le format, les genres, « Dans votre bibliothèque » et la raison en bas ; au verso
//! (Espace, I, le bouton ⓘ) le synopsis sur un voile noir à 88 %.
use gpui::{AnyElement, Div, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, size};
use serde_json::Value;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::back::verso;

/// `rounded-[1.75rem]`.
pub const RADIUS: f32 = 28.0;

fn white(alpha: f32) -> gpui::Rgba {
    theme::hex_alpha(0xFFFFFF, alpha)
}

fn black(alpha: f32) -> gpui::Rgba {
    theme::hex_alpha(0x000000, alpha)
}

fn text(card: &Value, key: &str) -> Option<String> {
    card.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Une pastille posée sur l'affiche (`border-white/25 bg-black/65`).
fn badge() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(10.0))
        .py(px(4.0))
        .rounded(theme::RADIUS_PILL)
        .border_1()
        .border_color(white(0.25))
        .bg(black(0.65))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(white(1.0))
}

/// Le format : film ou série, l'année, la durée ou les saisons (du verso).
pub fn format_of(card: &Value, verso: Option<&Value>) -> String {
    let kind = if text(card, "mediaType").as_deref() == Some("movie") {
        "swipe:movie"
    } else {
        "swipe:series"
    };
    let mut parts = vec![i18n::tr(kind)];
    if let Some(year) = card.get("year").and_then(Value::as_f64) {
        parts.push((year as i64).to_string());
    }
    if let Some(minutes) = verso
        .and_then(|verso| verso.get("runtimeMinutes"))
        .and_then(Value::as_f64)
    {
        parts.push(i18n::tr_with(
            "swipe:runtime",
            &[("minutes", (minutes as i64).to_string())],
        ));
    }
    if let Some(seasons) = verso.and_then(|verso| verso.get("seasons")).and_then(Value::as_f64) {
        parts.push(i18n::tr_with(
            "swipe:seasons",
            &[("count", (seasons as i64).to_string())],
        ));
    }
    parts.join(" · ")
}

fn recto(card: &Value, title: String, format: String) -> Vec<AnyElement> {
    let source = text(card, "source").filter(|source| source != "taste").map(|source| {
        let popular = source == "popular";
        badge()
            .child(icon(
                if popular { Icon::TrendUp } else { Icon::Compass },
                px(13.0),
                white(1.0),
            ))
            .child(i18n::tr(if popular {
                "swipe:sourcePopular"
            } else {
                "swipe:sourceExplore"
            }))
    });
    let rating = card
        .get("voteAverage")
        .and_then(Value::as_f64)
        .filter(|rating| *rating > 0.0)
        .map(|rating| {
            // `text-amber-300` (#fcd34d), écrit en dur par la référence.
            badge()
                .child(icon(Icon::StarFill, px(12.0), theme::hex(0xFCD34D)))
                .child(format!("{rating:.1}"))
        });
    let top = div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .top(px(12.0))
        .flex()
        .items_start()
        .justify_between()
        .child(source.map_or_else(|| div().into_any_element(), IntoElement::into_any_element))
        .children(rating);
    let genres: Vec<String> = card
        .get("genres")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|genre| genre.as_str().map(str::to_owned))
        .collect();
    let in_library = text(card, "jellyfinItemId").is_some();
    let reason = text(card, "reason");
    let bottom = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .pl(px(20.0))
        .pr(px(64.0))
        .pt(px(96.0))
        .pb(px(20.0))
        .rounded_b(px(RADIUS))
        .bg(linear_gradient(
            0.0,
            linear_color_stop(black(0.9), 0.0),
            linear_color_stop(black(0.0), 1.0),
        ))
        .text_color(white(1.0))
        .child(
            div()
                .text_size(px(24.0))
                .line_height(px(30.0))
                .font_weight(WEIGHT_BOLD)
                .child(title),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_size(px(14.0))
                .text_color(white(0.8))
                .child(format),
        )
        .children((!genres.is_empty()).then(|| {
            div()
                .mt(px(12.0))
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(genres.into_iter().map(|genre| {
                    div()
                        .px(px(10.0))
                        .py(px(2.0))
                        .rounded(theme::RADIUS_PILL)
                        .border_1()
                        .border_color(white(0.2))
                        .bg(white(0.1))
                        .text_size(px(12.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .child(genre)
                }))
        }))
        .child(
            div()
                .mt(px(12.0))
                .flex()
                .flex_col()
                .gap(px(4.0))
                .text_size(px(12.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(white(0.85))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(if in_library {
                            icon(Icon::Check, px(14.0), white(0.85)).into_any_element()
                        } else {
                            div()
                                .size(px(6.0))
                                .rounded(theme::RADIUS_PILL)
                                .bg(white(0.6))
                                .into_any_element()
                        })
                        .child(i18n::tr(if in_library {
                            "swipe:inLibrary"
                        } else {
                            "swipe:notInLibrary"
                        })),
                )
                .children(reason.map(|title| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(icon(Icon::Sparkle, px(14.0), white(0.85)))
                        .child(
                            div()
                                .truncate()
                                .child(i18n::tr_with("swipe:reason", &[("title", title)])),
                        )
                })),
        );
    vec![top.into_any_element(), bottom.into_any_element()]
}

/// La carte, à sa taille ; `top` : la carte du dessus (le verso, le bouton ⓘ).
pub fn face(card: &Value, verso_data: Option<&Value>, top: bool, info_open: bool, width: f32) -> Div {
    let height = width * 1.5;
    let key = text(card, "key").unwrap_or_default();
    let title = verso_data
        .and_then(|verso| verso.get("title"))
        .and_then(Value::as_str)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .or_else(|| text(card, "title"))
        .unwrap_or_default();
    let format = format_of(card, verso_data);
    let open = top && info_open;
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(RADIUS))
        .bg(theme::palette().surface_2)
        .border_1()
        .border_color(white(0.1))
        .shadow(vec![gpui::BoxShadow {
            color: black(0.8).into(),
            offset: gpui::point(px(0.0), px(24.0)),
            blur_radius: px(60.0),
            spread_radius: px(-20.0),
            inset: false,
        }])
        .child(
            ImageBox::new(SharedString::from(format!("refine-{key}")), text(card, "posterUrl"))
                .display_size(size(px(width), px(height)))
                .rounded(px(RADIUS))
                .eager(),
        )
        .children(if open {
            vec![verso(title, format, verso_data)]
        } else {
            recto(card, title, format)
        })
}
