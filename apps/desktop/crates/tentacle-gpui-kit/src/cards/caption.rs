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

/// La légende d'une affiche de GRILLE (`LibraryGridCard`) : l'année, puis « Film » ou « Série » —
/// deux mots côte à côte, sans point. Un ÉPISODE (le seul qui reste d'une série de Ma liste, D-50)
/// se légende comme en rangée : « S01E02 · Titre de l'épisode », la série en titre de carte.
pub(super) fn grid_caption(card: &tentacle_client::CardModel) -> Vec<String> {
    let item = &card.item;
    if item.r#type == "Episode" {
        return row_caption(card).filter(|text| !text.is_empty()).into_iter().collect();
    }
    let kind = if item.r#type == "Movie" {
        i18n::tr("common:movie")
    } else {
        i18n::tr("common:series")
    };
    item.production_year
        .map(|year| year.to_string())
        .into_iter()
        .chain(std::iter::once(kind))
        .collect()
}

/// La légende d'une vignette 16:9 : « S01E03 · Titre » d'un épisode, sinon l'année et la durée.
pub(super) fn landscape_caption(card: &tentacle_client::CardModel) -> Option<String> {
    if card.latest_caption.is_some() || card.item.r#type == "Episode" {
        return row_caption(card).filter(|text| !text.is_empty());
    }
    let year = card.item.production_year.map(|year| year.to_string());
    let parts: Vec<String> = year.into_iter().chain(card.runtime_label.clone()).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}
