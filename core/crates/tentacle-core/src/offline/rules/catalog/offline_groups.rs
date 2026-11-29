//! Regroupement du catalogue hors ligne, sur deux niveaux : films d'un côté ;
//! de l'autre les épisodes réunis par SAISON, puis les saisons par SÉRIE.
//!
//! Portage à l'identique de `catalog/offlineGroups.ts` (offline-core). Le
//! second niveau existe parce qu'une série de six saisons occupait six cartes
//! côte à côte : c'est la série qu'on cherche, la saison ne vient qu'après.
//!
//! Les numéros viennent de `item_meta`. Un titre hérité peut les avoir NULL le
//! temps du rattrapage : ces épisodes vont en fin de liste plutôt qu'exclus.
//!
//! Le tri par nom est celui de `localeCompare` (`js_collate`) ; la recherche
//! (`matchesSearch`, shared) est reçue en paramètre : elle n'est pas d'ici.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entry::{LAST, OfflineCatalogEntry, sort_order, truthy};
use crate::offline::rules::js_collate::js_locale_compare;
use crate::offline::rules::js_math::js_min;
use crate::text::js_trim;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSeasonGroup {
    /// Clé d'URL stable de la saison.
    pub key: String,
    pub series_id: Option<String>,
    pub series_name: String,
    pub season_id: Option<String>,
    pub season_number: Option<f64>,
    pub episodes: Vec<OfflineCatalogEntry>,
    /// Item dont les images illustrent le groupe (affiche de série, backdrop).
    pub poster_item_id: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineGroups {
    pub movies: Vec<OfflineCatalogEntry>,
    pub seasons: Vec<OfflineSeasonGroup>,
}

/// Clé stable d'une saison d'après une entrée — la même que celle du groupe.
/// Le `seasonId` est l'identité la plus fiable ; sinon on retombe sur la série
/// (une saison inconnue vaut mieux qu'un groupe par épisode).
pub fn season_key_of(entry: &OfflineCatalogEntry) -> String {
    if let Some(season_id) = truthy(entry.season_id.as_deref()) {
        return season_id.to_owned();
    }
    let series = entry
        .series_id
        .as_deref()
        .or(entry.series_name.as_deref())
        .unwrap_or("?");
    format!("series:{series}")
}

/// La différence de deux numéros, l'absent à la fin ; `None` : à égalité.
fn number_order(a: Option<f64>, b: Option<f64>) -> Option<Ordering> {
    let difference = a.unwrap_or(LAST) - b.unwrap_or(LAST);
    (difference != 0.0).then(|| sort_order(difference))
}

/// Ordre de diffusion : saison, puis épisode. Sans numéro → à la fin.
pub fn by_episode_number(a: &OfflineCatalogEntry, b: &OfflineCatalogEntry) -> Ordering {
    number_order(a.parent_index_number, b.parent_index_number)
        .or_else(|| number_order(a.index_number, b.index_number))
        .unwrap_or_else(|| js_locale_compare(a.title_or_empty(), b.title_or_empty()))
}

/// Range `item` dans le seau de `key`, les seaux dans l'ordre de leur première clé (une `Map`).
fn bucket<T>(buckets: &mut Vec<(String, Vec<T>)>, key: String, item: T) {
    match buckets.iter_mut().find(|(known, _)| *known == key) {
        Some((_, list)) => list.push(item),
        None => buckets.push((key, vec![item])),
    }
}

/// Films et groupes de saisons, prêts à afficher (déjà triés).
pub fn group_offline_entries(entries: &[OfflineCatalogEntry]) -> OfflineGroups {
    let mut movies: Vec<OfflineCatalogEntry> = Vec::new();
    let mut by_key: Vec<(String, Vec<OfflineCatalogEntry>)> = Vec::new();
    for entry in entries {
        if entry.is_episode() {
            bucket(&mut by_key, season_key_of(entry), entry.clone());
        } else {
            movies.push(entry.clone());
        }
    }
    let mut seasons: Vec<OfflineSeasonGroup> = Vec::new();
    for (key, mut episodes) in by_key {
        episodes.sort_by(by_episode_number);
        let Some(first) = episodes.first() else { continue };
        seasons.push(OfflineSeasonGroup {
            key,
            series_id: first.series_id.clone(),
            series_name: first
                .series_name
                .clone()
                .or_else(|| first.title.clone())
                .unwrap_or_default(),
            season_id: first.season_id.clone(),
            season_number: episodes.iter().find_map(|episode| episode.parent_index_number),
            poster_item_id: first.item_id.clone(),
            episodes,
        });
    }
    seasons.sort_by(|a, b| {
        js_locale_compare(&a.series_name, &b.series_name)
            .then_with(|| sort_order(a.season_number.unwrap_or(LAST) - b.season_number.unwrap_or(LAST)))
    });
    movies.sort_by(|a, b| js_locale_compare(a.title_or_empty(), b.title_or_empty()));
    OfflineGroups { movies, seasons }
}

/// Ce qu'une vignette doit montrer de la progression : une coche quand c'est
/// vu, une barre sinon — jamais les deux.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineWatchState {
    pub watched: bool,
    /// Pourcentage, ou `null` quand la durée est inconnue.
    pub percent: Option<f64>,
}

pub fn watch_state_of(entry: &OfflineCatalogEntry) -> OfflineWatchState {
    let unknown = |watched| OfflineWatchState { watched, percent: None };
    if entry.played {
        return unknown(true);
    }
    let runtime = entry.runtime_ticks.unwrap_or(0.0);
    if runtime <= 0.0 || entry.position_ticks <= 0.0 {
        return unknown(false);
    }
    OfflineWatchState {
        watched: false,
        percent: Some(js_min(100.0, (entry.position_ticks / runtime) * 100.0)),
    }
}

/// État d'un GROUPE (saison, série) : vu quand tout l'est. Un groupe
/// partiellement vu ne porte pas de barre : la fraction d'épisodes regardés
/// et l'avancement dans un épisode ne sont pas la même grandeur.
pub fn group_watch_state(entries: &[OfflineCatalogEntry]) -> OfflineWatchState {
    OfflineWatchState {
        watched: !entries.is_empty() && entries.iter().all(|entry| entry.played),
        percent: None,
    }
}

/// Le groupe correspond-il à la recherche (titre de série ou d'épisode) ?
/// `matches(candidat, terme)` : `matchesSearch` (shared), qui reçoit le terme BRUT.
pub fn season_group_matches(group: &OfflineSeasonGroup, needle: &str, matches: &dyn Fn(&str, &str) -> bool) -> bool {
    if js_trim(needle).is_empty() {
        return true;
    }
    matches(&group.series_name, needle)
        || group
            .episodes
            .iter()
            .any(|episode| matches(episode.title_or_empty(), needle))
}

/// Une série et ses saisons gardées.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSeriesGroup {
    /// Clé d'URL stable.
    pub key: String,
    pub series_id: Option<String>,
    pub series_name: String,
    /// Saisons triées par numéro, celles sans numéro à la fin.
    pub seasons: Vec<OfflineSeasonGroup>,
    pub episode_count: f64,
    /// Item dont les images illustrent la série (affiche verticale, bannière).
    pub poster_item_id: String,
}

/// Clé stable d'une série — celle de l'URL de la vue série locale.
/// L'identifiant de série est l'identité la plus fiable ; à défaut le nom
/// (pour une entrée : le nom de série, sinon le titre, comme le fait le groupe).
pub fn series_key_of(series_id: Option<&str>, series_name: Option<&str>, title: Option<&str>) -> String {
    match truthy(series_id) {
        Some(series_id) => series_id.to_owned(),
        None => format!("name:{}", series_name.or(title).unwrap_or("")),
    }
}

/// La clé de série d'une entrée du catalogue.
pub fn series_key_of_entry(entry: &OfflineCatalogEntry) -> String {
    series_key_of(
        entry.series_id.as_deref(),
        entry.series_name.as_deref(),
        entry.title.as_deref(),
    )
}

/// Réunit les saisons par série. L'entrée est la sortie de
/// `group_offline_entries`, donc déjà triée — l'ordre des saisons en découle.
pub fn group_seasons_by_series(seasons: &[OfflineSeasonGroup]) -> Vec<OfflineSeriesGroup> {
    let mut by_key: Vec<(String, Vec<OfflineSeasonGroup>)> = Vec::new();
    for season in seasons {
        let key = series_key_of(season.series_id.as_deref(), Some(&season.series_name), None);
        bucket(&mut by_key, key, season.clone());
    }
    let mut series: Vec<OfflineSeriesGroup> = Vec::new();
    for (key, mut ordered) in by_key {
        ordered.sort_by(|a, b| sort_order(a.season_number.unwrap_or(LAST) - b.season_number.unwrap_or(LAST)));
        let Some(first) = ordered.first() else { continue };
        // Exact : un catalogue n'a jamais 2^53 épisodes.
        #[allow(clippy::cast_precision_loss)]
        let episode_count = ordered.iter().map(|season| season.episodes.len()).sum::<usize>() as f64;
        series.push(OfflineSeriesGroup {
            key,
            series_id: first.series_id.clone(),
            series_name: first.series_name.clone(),
            episode_count,
            poster_item_id: first.poster_item_id.clone(),
            seasons: ordered,
        });
    }
    series.sort_by(|a, b| js_locale_compare(&a.series_name, &b.series_name));
    series
}

/// La série correspond-elle à la recherche (son titre, ou celui d'un épisode) ?
pub fn series_group_matches(group: &OfflineSeriesGroup, needle: &str, matches: &dyn Fn(&str, &str) -> bool) -> bool {
    needle.is_empty()
        || group
            .seasons
            .iter()
            .any(|season| season_group_matches(season, needle, matches))
}

/// Le libellé d'une saison : sa clé i18n et son numéro. ⚠️ Les clés ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineSeasonLabel {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    /// Le paramètre `num` de la clé ; absent du repli.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub num: Option<f64>,
}

/// « Saison 2 », ou le repli quand le numéro manque encore.
pub fn season_label(season_number: Option<f64>) -> OfflineSeasonLabel {
    let key = if season_number.is_some() {
        "downloads:seasonLabel"
    } else {
        "downloads:seasonUnknown"
    };
    OfflineSeasonLabel {
        key,
        num: season_number,
    }
}
