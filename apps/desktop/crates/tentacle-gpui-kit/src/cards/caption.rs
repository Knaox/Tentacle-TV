//! Les MOTS d'une carte : son titre, sa légende. Les faits viennent du moteur (`CardModel`) ; ici
//! on ne fait que les poser en mots (i18n).
use gpui::{Context, Div, Window, div, prelude::*, px};

use super::card::{CardCaption, TitleCard};
use crate::components::{self, TitleSize};
use crate::i18n;
use crate::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};

/// Le titre d'une carte : la SÉRIE d'un épisode, sinon le titre.
pub fn card_title(card: &tentacle_client::CardModel) -> String {
    let item = &card.item;
    match (item.r#type.as_str(), &item.series_name) {
        ("Episode", Some(series)) => series.clone(),
        _ => item.name.clone(),
    }
}

/// La légende d'une affiche de rangée : ce qu'une carte regroupée apporte (« 3 nouveaux
/// épisodes »), « S01E02 · Titre » d'un épisode, sinon l'année. Les mots viennent du moteur.
pub(super) fn row_caption(card: &tentacle_client::CardModel) -> Option<String> {
    if let Some(parts) = &card.latest_caption {
        let words: Vec<String> = parts
            .iter()
            .map(|part| match part.count {
                Some(count) => i18n::tr_with(part.key, &[("count", count.to_string())]),
                None => i18n::tr(part.key),
            })
            .collect();
        return Some(words.join(" · "));
    }
    let item = &card.item;
    if item.r#type == "Episode" {
        let parts: Vec<&str> = [card.episode_code.as_deref(), Some(item.name.as_str())]
            .into_iter()
            .flatten()
            .filter(|text| !text.is_empty())
            .collect();
        return Some(parts.join(" · "));
    }
    item.production_year.map(|year| year.to_string())
}

/// La légende d'un résultat de RECHERCHE (`SearchResultCard`) : le TYPE d'abord, puis l'année,
/// d'un point médian — « Film · 1968 », « Collection · 2004 » ; un autre type se dit tel quel.
pub(super) fn search_caption(card: &tentacle_client::CardModel) -> String {
    let item = &card.item;
    let kind = match item.r#type.as_str() {
        "Movie" => i18n::tr("common:movie"),
        "Series" => i18n::tr("common:series"),
        "BoxSet" => i18n::tr("media:kindCollection"),
        other => other.to_owned(),
    };
    match item.production_year {
        Some(year) => format!("{kind} · {year}"),
        None => kind,
    }
}

/// La légende d'une affiche de GRILLE : l'année et la durée d'un film (« 1958 · 2 h 08 »), « 2008 · Série ».
/// Un ÉPISODE (le seul qui reste d'une série de Ma liste, D-50) se légende comme en rangée : « S01E02 · Titre
/// de l'épisode », la série en titre de carte.
pub(super) fn grid_caption(card: &tentacle_client::CardModel) -> Vec<String> {
    let item = &card.item;
    if item.r#type == "Episode" {
        return row_caption(card).filter(|text| !text.is_empty()).into_iter().collect();
    }
    let kind = match item.r#type.as_str() {
        // Sans durée connue, on dit au moins ce que c'est.
        "Movie" => (item.run_time_ticks.and_then(length)).unwrap_or_else(|| i18n::tr("common:movie")),
        _ => i18n::tr("common:series"),
    };
    let year = item.production_year.map(|year| year.to_string());
    vec![year.into_iter().chain(Some(kind)).collect::<Vec<_>>().join(" · ")]
}

/// « 2 h 08 », « 12 min ». PUR.
fn length(ticks: i64) -> Option<String> {
    match (ticks + 300_000_000) / 600_000_000 {
        ..1 => None,
        minutes @ 1..60 => Some(format!("{minutes} min")),
        minutes => Some(format!("{} h {:02}", minutes / 60, minutes % 60)),
    }
}

/// La légende d'une vignette 16:9 : « S01E03 · Titre » d'un épisode, sinon l'année et la durée.
pub(super) fn landscape_caption(card: &tentacle_client::CardModel) -> Option<String> {
    if card.latest_caption.is_some() || card.item.r#type == "Episode" {
        return row_caption(card).filter(|text| !text.is_empty());
    }
    let year = card.item.production_year.map(|year| year.to_string());
    let parts: Vec<String> = year.into_iter().chain(runtime(card)).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// La durée d'une carte, écrite comme partout ailleurs : le moteur la donne serrée (« 1h 42min »). PUR.
pub fn runtime(card: &tentacle_client::CardModel) -> Option<String> {
    card.runtime_label.as_deref().map(spaced)
}

/// « 1h 42min » → « 1 h 42 », « 3min » → « 3 min » ; toute autre écriture reste. PUR.
pub fn spaced(label: &str) -> String {
    let whole = label.strip_suffix("min").unwrap_or(label);
    match whole.split_once("h ") {
        Some((hours, minutes)) if !hours.ends_with(' ') => format!("{hours} h {minutes}"),
        None if whole.len() < label.len() && !whole.ends_with(' ') => format!("{whole} min"),
        _ => label.to_owned(),
    }
}

impl TitleCard {
    /// La légende, sous l'image.
    pub(super) fn caption_words(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.outside.as_ref().is_some_and(|outside| outside.face.bare) {
            return div();
        }
        let p = theme::palette();
        let (title, words): (_, Vec<String>) = if self.landscape() {
            (
                card_title(&self.model),
                landscape_caption(&self.model).into_iter().collect(),
            )
        } else {
            let words = match self.caption {
                CardCaption::Row => row_caption(&self.model).into_iter().collect(),
                CardCaption::Grid | CardCaption::Grand => grid_caption(&self.model),
                CardCaption::Search => vec![search_caption(&self.model)],
            };
            (card_title(&self.model), words)
        };
        let (points, weight) = if self.landscape() {
            (15.0, WEIGHT_650)
        } else {
            (14.0, WEIGHT_SEMIBOLD)
        };
        let grand = !self.landscape() && self.caption == CardCaption::Grand;
        let name = if grand {
            // `clamp(26px, 2.7vw, 40px)`.
            let points = (self.window_width * 0.027).clamp(26.0, 40.0);
            let name = components::title(title, TitleSize::D2)
                .points(px(points))
                .max_width(self.width)
                .lines(2);
            div().pt(px(6.0)).pb(px(4.0)).text_color(p.text_primary).child(name)
        } else {
            div()
                .text_size(px(points))
                .line_height(px(20.0))
                .font_weight(weight)
                .text_color(p.text_primary)
                .truncate()
                .child(title)
        };
        if let Some(lines) = self.outside_caption() {
            let under = self.outside_layer(|dress| &dress.under, self.rest_size(), window, cx);
            return div().w(self.width).child(name).child(Self::stacked(lines, under));
        }
        div().w(self.width).child(name).children((!words.is_empty()).then(|| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(13.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .children(words.into_iter().map(|text| div().truncate().child(text)))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{length, spaced};

    #[test]
    fn the_length_of_the_engine_gets_its_spaces() {
        assert_eq!(spaced("1h 42min"), "1 h 42");
        assert_eq!(spaced("3min"), "3 min");
        assert_eq!(spaced("2 h 08"), "2 h 08");
        assert_eq!(spaced("15 min"), "15 min");
    }

    #[test]
    fn a_length_is_written_short() {
        assert_eq!(length(0), None);
        assert_eq!(length(15 * 600_000_000).as_deref(), Some("15 min"));
        assert_eq!(length(128 * 600_000_000).as_deref(), Some("2 h 08"));
    }
}
