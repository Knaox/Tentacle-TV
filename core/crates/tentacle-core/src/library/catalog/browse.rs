//! PARCOURIR UNE BIBLIOTHÈQUE — l'état de sa grille (recherche, genres,
//! studios, plateformes, années, note, statut, favoris, langues, tri), tel
//! qu'il vit dans l'ADRESSE de la page, et la requête de catalogue qu'il donne.
//! Portage à l'identique de `apps/web/src/hooks/useLibraryFilters.ts`
//! (`parseQuery`, `serializeQuery`, `yearsBetween`, les gestes, `activeCount`)
//! et de la requête de `LibraryGrid.tsx`.
//!
//! L'adresse garde l'état : l'historique le restitue (retour d'une fiche), il
//! survit au rechargement et au partage du lien. Seuls les réglages qui
//! s'écartent du défaut y sont écrits.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::query::CatalogFilters;
use super::search_params::SearchParams;

/// L'état de la grille d'une bibliothèque.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryBrowseState")]
pub struct BrowseState {
    pub search: String,
    pub genre_ids: Vec<String>,
    pub studio_ids: Vec<String>,
    pub platform_ids: Vec<i64>,
    pub year_from: Option<i64>,
    pub year_to: Option<i64>,
    pub rating_min: Option<f64>,
    pub status_filter: Option<String>,
    pub is_favorite: bool,
    /// Langue audio / de sous-titres (code normalisé, « fr ») — Jellyfin 12+.
    pub audio_lang: Option<String>,
    pub subtitle_lang: Option<String>,
    pub sort_by: String,
    pub sort_order: String,
}

pub const DEFAULT_SORT_BY: &str = "SortName";
pub const DEFAULT_SORT_ORDER: &str = "Ascending";

impl Default for BrowseState {
    fn default() -> Self {
        Self {
            search: String::new(),
            genre_ids: Vec::new(),
            studio_ids: Vec::new(),
            platform_ids: Vec::new(),
            year_from: None,
            year_to: None,
            rating_min: None,
            status_filter: None,
            is_favorite: false,
            audio_lang: None,
            subtitle_lang: None,
            sort_by: DEFAULT_SORT_BY.to_owned(),
            sort_order: DEFAULT_SORT_ORDER.to_owned(),
        }
    }
}

/// Un geste sur la grille.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryBrowseGesture")]
pub enum BrowseGesture {
    SetSearch {
        value: String,
    },
    ToggleGenre {
        id: String,
    },
    ToggleStudio {
        id: String,
    },
    TogglePlatform {
        id: i64,
    },
    SetYearFrom {
        value: Option<i64>,
    },
    SetYearTo {
        value: Option<i64>,
    },
    SetRatingMin {
        value: Option<f64>,
    },
    SetStatusFilter {
        value: Option<String>,
    },
    SetIsFavorite {
        value: bool,
    },
    SetAudioLang {
        value: Option<String>,
    },
    SetSubtitleLang {
        value: Option<String>,
    },
    SetSortBy {
        value: String,
    },
    SetSortOrder {
        value: String,
    },
    /// Choisir un tri, dans son sens d'origine ; le retoucher l'inverse.
    PickSort {
        value: String,
        order: String,
    },
    /// Un statut qu'on touche : posé, ou retiré s'il l'était déjà. Les favoris ne bougent pas.
    ToggleStatus {
        value: String,
    },
    /// Une pastille de statut : le statut posé, les favoris retirés (les deux ne se cumulent pas).
    PickStatus {
        value: Option<String>,
    },
    /// La pastille des favoris : basculée ; posée, elle retire le statut.
    ToggleFavorite,
    ClearYears,
    ClearRating,
    /// « Réinitialiser » : tous les filtres, PAS la recherche (le champ reste sous les yeux).
    Reset,
}

fn toggle_in<T: PartialEq + Clone>(list: &[T], id: &T) -> Vec<T> {
    if list.contains(id) {
        list.iter().filter(|known| *known != id).cloned().collect()
    } else {
        list.iter().cloned().chain(std::iter::once(id.clone())).collect()
    }
}

pub fn apply(state: &BrowseState, gesture: BrowseGesture) -> BrowseState {
    use BrowseGesture as G;
    let mut next = state.clone();
    match gesture {
        G::SetSearch { value } => next.search = value,
        G::ToggleGenre { id } => next.genre_ids = toggle_in(&state.genre_ids, &id),
        G::ToggleStudio { id } => next.studio_ids = toggle_in(&state.studio_ids, &id),
        G::TogglePlatform { id } => next.platform_ids = toggle_in(&state.platform_ids, &id),
        G::SetYearFrom { value } => next.year_from = value,
        G::SetYearTo { value } => next.year_to = value,
        G::SetRatingMin { value } => next.rating_min = value,
        G::SetStatusFilter { value } => next.status_filter = value,
        G::SetIsFavorite { value } => next.is_favorite = value,
        G::SetAudioLang { value } => next.audio_lang = value,
        G::SetSubtitleLang { value } => next.subtitle_lang = value,
        G::SetSortBy { value } => next.sort_by = value,
        G::SetSortOrder { value } => next.sort_order = value,
        G::PickSort { value, order } => {
            next.sort_order = match (state.sort_by == value, state.sort_order.as_str()) {
                (false, _) => order,
                (true, "Descending") => "Ascending".to_owned(),
                (true, _) => "Descending".to_owned(),
            };
            next.sort_by = value;
        }
        G::ToggleStatus { value } => {
            next.status_filter = Some(value).filter(|value| state.status_filter.as_ref() != Some(value));
        }
        G::PickStatus { value } => {
            next.status_filter = value;
            next.is_favorite = false;
        }
        G::ToggleFavorite => {
            next.is_favorite = !state.is_favorite;
            if next.is_favorite {
                next.status_filter = None;
            }
        }
        G::ClearYears => (next.year_from, next.year_to) = (None, None),
        G::ClearRating => next.rating_min = None,
        G::Reset => {
            next = BrowseState {
                search: state.search.clone(),
                ..BrowseState::default()
            }
        }
    }
    next
}

/// Le nombre de filtres posés (la recherche n'en est pas un).
pub fn active_count(state: &BrowseState) -> u32 {
    [
        !state.genre_ids.is_empty(),
        !state.studio_ids.is_empty(),
        !state.platform_ids.is_empty(),
        state.year_from.is_some() || state.year_to.is_some(),
        state.rating_min.is_some(),
        state.status_filter.as_deref().is_some_and(|status| !status.is_empty()),
        state.is_favorite,
        state.audio_lang.as_deref().is_some_and(|lang| !lang.is_empty()),
        state.subtitle_lang.as_deref().is_some_and(|lang| !lang.is_empty()),
    ]
    .into_iter()
    .filter(|posed| *posed)
    .count() as u32
}

/// Un nombre lu dans l'adresse (`Number(v)`, fini) ; vide : rien.
fn number(value: Option<&str>) -> Option<f64> {
    let value = value.filter(|value| !value.is_empty())?;
    let parsed = crate::text::js_trim(value)
        .parse::<f64>()
        .ok()
        .or_else(|| crate::text::js_trim(value).is_empty().then_some(0.0))?;
    parsed.is_finite().then_some(parsed)
}

fn split_ids(value: Option<&str>) -> Vec<String> {
    value
        .unwrap_or("")
        .split(',')
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

/// L'état lu dans l'adresse de la page (`?q=…&genres=…`).
pub fn parse_query(query: &str) -> BrowseState {
    let params = SearchParams::parse(query);
    let get = |key: &str| params.get(key);
    BrowseState {
        search: get("q").unwrap_or("").to_owned(),
        genre_ids: split_ids(get("genres")),
        studio_ids: split_ids(get("studios")),
        platform_ids: split_ids(get("platforms"))
            .iter()
            .filter_map(|id| number(Some(id)))
            .map(|id| id as i64)
            .collect(),
        year_from: number(get("from")).map(|year| year as i64),
        year_to: number(get("to")).map(|year| year as i64),
        rating_min: number(get("rating")),
        status_filter: get("status").map(str::to_owned),
        is_favorite: get("fav") == Some("1"),
        audio_lang: get("audio").map(str::to_owned),
        subtitle_lang: get("subs").map(str::to_owned),
        sort_by: get("sort").unwrap_or(DEFAULT_SORT_BY).to_owned(),
        sort_order: if get("order") == Some("desc") {
            "Descending".to_owned()
        } else {
            DEFAULT_SORT_ORDER.to_owned()
        },
    }
}

/// `String(n)` pour une note : un entier s'écrit sans « .0 » (Rust aussi).
fn js_number(value: f64) -> String {
    format!("{value}")
}

/// L'adresse de la page avec cet état, les autres paramètres de `base` gardés.
pub fn serialize_query(state: &BrowseState, base: &str) -> String {
    let mut params = SearchParams::parse(base);
    let joined = |ids: &[String]| Some(ids.join(",")).filter(|text| !text.is_empty());
    let platforms: Vec<String> = state.platform_ids.iter().map(|id| id.to_string()).collect();
    let text = |value: &Option<String>| value.clone().filter(|text| !text.is_empty());
    params.put("q", Some(state.search.clone()).filter(|search| !search.is_empty()));
    params.put("genres", joined(&state.genre_ids));
    params.put("studios", joined(&state.studio_ids));
    params.put("platforms", joined(&platforms));
    params.put("from", state.year_from.map(|year| year.to_string()));
    params.put("to", state.year_to.map(|year| year.to_string()));
    params.put("rating", state.rating_min.map(js_number));
    params.put("status", text(&state.status_filter));
    params.put("fav", state.is_favorite.then(|| "1".to_owned()));
    params.put("audio", text(&state.audio_lang));
    params.put("subs", text(&state.subtitle_lang));
    params.put(
        "sort",
        (state.sort_by != DEFAULT_SORT_BY).then(|| state.sort_by.clone()),
    );
    params.put("order", (state.sort_order == "Descending").then(|| "desc".to_owned()));
    params.to_string()
}

/// Les années d'un intervalle, au format que Jellyfin attend (`Years`) ;
/// `None` sans borne. Une borne seule court jusqu'à l'année courante, ou depuis 1900.
pub fn years_between(year_from: Option<i64>, year_to: Option<i64>, current_year: i64) -> Option<Vec<String>> {
    // `!yearFrom && !yearTo` : une borne nulle ne borne pas non plus.
    if year_from.unwrap_or(0) == 0 && year_to.unwrap_or(0) == 0 {
        return None;
    }
    Some(
        (year_from.unwrap_or(1900)..=year_to.unwrap_or(current_year))
            .map(|year| year.to_string())
            .collect(),
    )
}

/// La requête de catalogue de la grille : `audio` et `subtitles` sont les codes
/// Jellyfin de la langue choisie (`languageValues`), `None` sans choix ou sans
/// capacité. Les plateformes filtrent côté client : on lit alors large (500).
pub fn catalog_filters(
    state: &BrowseState,
    audio: Option<Vec<String>>,
    subtitles: Option<Vec<String>>,
    current_year: i64,
) -> CatalogFilters {
    let filled = |ids: &[String]| Some(ids.to_vec()).filter(|ids| !ids.is_empty());
    CatalogFilters {
        search_term: Some(state.search.clone()),
        sort_by: Some(state.sort_by.clone()),
        sort_order: Some(state.sort_order.clone()),
        genre_ids: filled(&state.genre_ids),
        studio_ids: filled(&state.studio_ids),
        years: years_between(state.year_from, state.year_to, current_year),
        status_filter: state.status_filter.clone().filter(|status| !status.is_empty()),
        min_community_rating: state.rating_min,
        is_favorite: state.is_favorite.then_some(true),
        audio_languages: audio,
        subtitle_languages: subtitles,
        limit: Some(if state.platform_ids.is_empty() { 50 } else { 500 }),
        ..CatalogFilters::default()
    }
}
