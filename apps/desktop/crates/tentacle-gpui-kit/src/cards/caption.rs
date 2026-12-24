//! Les MOTS d'une carte : son titre, sa légende. Les faits viennent du moteur (`CardModel`) ; ici
//! on ne fait que les poser en mots (i18n).
use crate::i18n;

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
