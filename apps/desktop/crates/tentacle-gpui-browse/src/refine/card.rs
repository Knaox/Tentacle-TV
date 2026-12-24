//! UNE CARTE de la pile : l'affiche seule, coins de 20 et sa grande ombre ; ce qu'elle raconte est écrit à
//! côté (`side.rs`). Et la lecture d'une carte de la pile (`Value` du moteur).
use gpui::{Div, SharedString, div, prelude::*, px, size};
use serde_json::Value;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme;

pub const RADIUS: f32 = 20.0;

pub(super) fn text(card: &Value, key: &str) -> Option<String> {
    card.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub(super) fn number(card: &Value, key: &str) -> Option<f64> {
    card.get(key).and_then(Value::as_f64)
}

/// Le titre dans la langue de l'interface (du verso), sinon celui de la pile.
pub(super) fn title_of(card: &Value, verso: Option<&Value>) -> String {
    verso
        .and_then(|verso| text(verso, "title"))
        .or_else(|| text(card, "title"))
        .unwrap_or_default()
}

/// « Film · 1950 · 88 min · Drame, Mystère » : la sorte, l'année, la durée ou les saisons, les genres.
pub(super) fn facts_of(card: &Value, verso: Option<&Value>) -> String {
    let movie = text(card, "mediaType").as_deref() == Some("movie");
    let mut parts = vec![i18n::tr(if movie { "swipe:movie" } else { "swipe:series" })];
    parts.extend(number(card, "year").map(|year| (year as i64).to_string()));
    parts.extend(verso.and_then(|verso| number(verso, "runtimeMinutes")).map(|minutes| {
        let minutes = minutes as i64;
        match minutes / 60 {
            0 => i18n::tr_with("mueDiscover:minutes", &[("count", minutes.to_string())]),
            hours => i18n::tr_with(
                "mueDiscover:hours",
                &[
                    ("hours", hours.to_string()),
                    ("minutes", format!("{:02}", minutes % 60)),
                ],
            ),
        }
    }));
    parts.extend(
        verso
            .and_then(|verso| number(verso, "seasons"))
            .map(|seasons| i18n::tr_with("swipe:seasons", &[("count", (seasons as i64).to_string())])),
    );
    let genres: Vec<&str> = card
        .get("genres")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(3)
        .collect();
    if !genres.is_empty() {
        parts.push(genres.join(", "));
    }
    parts.join(" · ")
}

/// L'affiche, à sa taille.
pub(super) fn face(card: &Value, width: f32) -> Div {
    let height = width * 1.5;
    let key = text(card, "key").unwrap_or_default();
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(RADIUS))
        .bg(theme::palette().surface_2)
        .shadow(vec![gpui::BoxShadow {
            color: theme::hex_alpha(0x000000, 0.75).into(),
            offset: gpui::point(px(0.0), px(30.0)),
            blur_radius: px(60.0),
            spread_radius: px(-24.0),
            inset: false,
        }])
        .child(
            ImageBox::new(SharedString::from(format!("refine-{key}")), text(card, "posterUrl"))
                .display_size(size(px(width), px(height)))
                .rounded(px(RADIUS))
                .eager(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_facts_say_what_is_known_and_nothing_else() {
        let card = serde_json::json!({ "mediaType": "movie", "year": 1950, "genres": ["Drame", "Mystère"], "title": "Rashomon" });
        let bare = facts_of(&card, None);
        assert!(bare.contains("1950") && bare.ends_with("Drame, Mystère"), "{bare}");
        let verso = serde_json::json!({ "title": "Rashōmon", "runtimeMinutes": 88 });
        assert!(facts_of(&card, Some(&verso)).contains("1 h 28"));
        assert_eq!(title_of(&card, Some(&verso)), "Rashōmon");
        assert_eq!(title_of(&card, None), "Rashomon");
    }
}
