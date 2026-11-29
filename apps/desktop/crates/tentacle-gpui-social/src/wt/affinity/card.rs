//! UNE CARTE de la pile de groupe — `SwipeCardFace.tsx` et `SwipeCardRecto.tsx` en mode `binary`
//! (ni verso, ni bouton ⓘ) : l'affiche plein cadre (rayon 28, filet blanc à 10 %, ombre portée),
//! en haut l'origine et la note, en bas sur un dégradé le titre, le format, les genres, « Dans
//! votre bibliothèque » et la raison ; et les deux TAMPONS du glisser (« J'aime », « Non merci »),
//! dont l'opacité suit la règle du verdict (`stamp_strength`).
//!
//! Dessinée d'après la référence, pas empruntée à « Affiner » (`browse`, une autre zone).
use gpui::{AnyElement, Div, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, size};
use serde_json::Value;
use tentacle_client::SwipeVerdict;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_EXTRABOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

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

/// `rounded-full border-white/25 bg-black/65 px-2.5 py-1 text-xs font-semibold`.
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

fn format_of(card: &Value) -> String {
    let movie = text(card, "mediaType").as_deref() == Some("movie");
    let mut parts = vec![i18n::tr(if movie { "swipe:movie" } else { "swipe:series" })];
    if let Some(year) = card.get("year").and_then(Value::as_f64) {
        parts.push((year as i64).to_string());
    }
    // Posés par `details.rs` (le verso d'« Affiner ») : la durée d'un film, les saisons d'une série.
    if let Some(minutes) = card.get("runtimeMinutes").and_then(Value::as_f64).filter(|n| *n > 0.0) {
        parts.push(i18n::tr_with(
            "swipe:runtime",
            &[("minutes", (minutes as i64).to_string())],
        ));
    }
    if let Some(seasons) = card.get("seasons").and_then(Value::as_f64).filter(|n| *n > 0.0) {
        parts.push(tentacle_gpui_kit::t!("swipe:seasons", count = seasons as i64));
    }
    parts.join(" · ")
}

fn top_row(card: &Value) -> Div {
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
            badge()
                .child(icon(Icon::StarFill, px(12.0), theme::hex(0xFCD34D)))
                .child(format!("{rating:.1}"))
        });
    div()
        .absolute()
        .left(px(12.0))
        .right(px(12.0))
        .top(px(12.0))
        .flex()
        .items_start()
        .justify_between()
        .child(source.map_or_else(|| div().into_any_element(), IntoElement::into_any_element))
        .children(rating)
}

fn bottom(card: &Value) -> Div {
    let genres: Vec<String> = card
        .get("genres")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|genre| genre.as_str().map(str::to_owned))
        .collect();
    let in_library = text(card, "jellyfinItemId").is_some();
    let line = |glyph: AnyElement, said: String| div().flex().items_center().gap(px(6.0)).child(glyph).child(said);
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .pl(px(20.0))
        .pr(px(64.0))
        .pt(px(96.0))
        .pb(px(20.0))
        // `from-black/90 via-black/60 to-transparent`.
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
                .child(text(card, "title").unwrap_or_default()),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_size(px(14.0))
                .text_color(white(0.8))
                .child(format_of(card)),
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
                .child(line(
                    if in_library {
                        icon(Icon::Check, px(14.0), white(0.85)).into_any_element()
                    } else {
                        div()
                            .size(px(6.0))
                            .rounded(theme::RADIUS_PILL)
                            .bg(white(0.6))
                            .into_any_element()
                    },
                    i18n::tr(if in_library {
                        "swipe:inLibrary"
                    } else {
                        "swipe:notInLibrary"
                    }),
                ))
                .children(text(card, "reason").map(|title| {
                    line(
                        icon(Icon::Sparkle, px(14.0), white(0.85)).into_any_element(),
                        i18n::tr_with("swipe:reason", &[("title", title)]),
                    )
                })),
        )
}

/// Un tampon du glisser (`SwipeStamps`) : bord de 3, fond noir à 55 %, majuscules ; à gauche
/// « J'aime » (émeraude), à droite « Non merci » (rose).
fn stamp(verdict: SwipeVerdict, strength: f32) -> Div {
    let like = verdict == SwipeVerdict::Like;
    let (border, ink) = if like {
        (0x34D399, 0x6EE7B7)
    } else {
        (0xFB7185, 0xFDA4AF)
    };
    let placed = div().absolute().top(px(32.0));
    let placed = if like {
        placed.left(px(24.0))
    } else {
        placed.right(px(24.0))
    };
    placed
        .opacity(strength)
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(12.0))
        .border(px(3.0))
        .border_color(theme::hex(border))
        .bg(black(0.55))
        .shadow(theme::elev_2())
        .text_size(px(20.0))
        .font_weight(WEIGHT_EXTRABOLD)
        .text_color(theme::hex(ink))
        .child(icon(
            if like { Icon::HeartFill } else { Icon::XBold },
            px(20.0),
            theme::hex(ink),
        ))
        .child(i18n::tr(if like { "swipe:stampLike" } else { "swipe:stampNope" }).to_uppercase())
}

/// La carte à sa taille ; `drag` : l'écart du glisser (la carte du dessus porte ses tampons).
pub fn face(card: &Value, width: f32, drag: Option<(f32, f32)>) -> Div {
    let height = width * 1.5;
    let key = text(card, "key").unwrap_or_default();
    let poster = text(card, "posterUrl");
    let fallback = poster.is_none().then(|| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(32.0))
            .bg(theme::cta_brand_gradient())
            .text_size(px(24.0))
            .font_weight(WEIGHT_BOLD)
            .text_color(white(1.0))
            .child(text(card, "title").unwrap_or_default())
    });
    let stamps = drag.map(|(dx, dy)| {
        let strength = |verdict: SwipeVerdict| verdict.stamp_strength(f64::from(dx), f64::from(dy)) as f32;
        vec![
            stamp(SwipeVerdict::Like, strength(SwipeVerdict::Like)),
            stamp(SwipeVerdict::Dislike, strength(SwipeVerdict::Dislike)),
        ]
    });
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(RADIUS))
        .overflow_hidden()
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
        .children(poster.map(|url| {
            ImageBox::new(SharedString::from(format!("affinity-{key}")), Some(url))
                .display_size(size(px(width), px(height)))
                .rounded(px(RADIUS))
                .eager()
        }))
        .children(fallback)
        .child(top_row(card))
        .child(bottom(card))
        .children(stamps.into_iter().flatten())
}
