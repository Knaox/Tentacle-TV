//! LE CATALOGUE d'une bibliothèque — la requête d'une page de ses titres
//! (tri, filtres, tranche), et ce qu'on garde de la réponse. Portage à
//! l'identique de `packages/api-client/src/hooks/useLibraryCatalog.ts`
//! (`catalogItemTypes`, `catalogFilterParams`, le chemin de la page,
//! `catalogNextPage`) et du chemin de comptage de `useLibraryCatalogCounts.ts`.
//!
//! Les chemins sont ceux de l'API de Jellyfin, au caractère près : c'est ce
//! qu'un test rejoue contre des réponses enregistrées.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::js_uri::encode_uri_component;

/// Le poids d'une page : ce que ses cartes demandent à Jellyfin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CatalogFields {
    Grid,
    /// Une grille entière et de quoi en dire les repères (`wall::marks`).
    Marked,
    Light,
    #[default]
    Full,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct CatalogFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sort_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sort_order: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub genre_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub years: Option<Vec<String>>,
    /// `IsUnplayed`, `IsPlayed`, `IsResumable`…
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub status_filter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub search_term: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub min_community_rating: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub is_favorite: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub studio_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub audio_languages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subtitle_languages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fields: Option<CatalogFields>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_starts_with_or_greater: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_less_than: Option<String>,
    /// Le début de la tranche (un palier de note : la liste triée par note).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub offset: Option<i64>,
    /// La longueur de la tranche.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_items: Option<i64>,
}

/// Une liste non vide.
fn filled(list: &Option<Vec<String>>) -> Option<&[String]> {
    list.as_deref().filter(|values| !values.is_empty())
}

/// Un texte non vide (ce que JavaScript tient pour vrai).
fn text(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.is_empty())
}

/// Les types demandés : « à reprendre » se lit sur les épisodes, pas les séries.
pub fn catalog_item_types(filters: &CatalogFilters) -> &'static str {
    if filters.status_filter.as_deref() == Some("IsResumable") {
        "Movie,Episode"
    } else {
        "Movie,Series"
    }
}

/// Les filtres, en paramètres de la requête (chacun précédé de `&`).
pub fn catalog_filter_params(filters: &CatalogFilters) -> String {
    let mut params = String::new();
    let encoded = |values: &[String]| {
        values
            .iter()
            .map(|value| encode_uri_component(value))
            .collect::<Vec<_>>()
            .join(",")
    };
    if let Some(from) = text(&filters.name_starts_with_or_greater) {
        params += &format!("&NameStartsWithOrGreater={}", encode_uri_component(from));
    }
    if let Some(before) = text(&filters.name_less_than) {
        params += &format!("&NameLessThan={}", encode_uri_component(before));
    }
    if let Some(ids) = filled(&filters.genre_ids) {
        params += &format!("&GenreIds={}", ids.join(","));
    }
    if let Some(years) = filled(&filters.years) {
        params += &format!("&Years={}", years.join(","));
    }
    if let Some(status) = text(&filters.status_filter) {
        params += &format!("&Filters={status}");
    }
    if filters.is_favorite == Some(true) {
        params += "&IsFavorite=true";
    }
    if let Some(rating) = filters.min_community_rating {
        params += &format!("&MinCommunityRating={rating}");
    }
    if let Some(ids) = filled(&filters.studio_ids) {
        params += &format!("&StudioIds={}", ids.join(","));
    }
    if let Some(languages) = filled(&filters.audio_languages) {
        params += &format!("&AudioLanguages={}", encoded(languages));
    }
    if let Some(languages) = filled(&filters.subtitle_languages) {
        params += &format!("&SubtitleLanguages={}", encoded(languages));
    }
    if let Some(term) = text(&filters.search_term).filter(|term| term.encode_utf16().count() >= 2) {
        params += &format!("&searchTerm={}", encode_uri_component(term));
    }
    params
}

/// Le chemin d'une page du catalogue ; `page_start` : où elle commence (la
/// première : le début de la tranche).
pub fn catalog_page_path(user_id: &str, library_id: &str, filters: &CatalogFilters, page_start: Option<i64>) -> String {
    let field_list = match filters.fields.unwrap_or_default() {
        CatalogFields::Grid => "RecursiveItemCount",
        CatalogFields::Marked => "RecursiveItemCount,SortName,DateCreated",
        CatalogFields::Light => "PrimaryImageAspectRatio,RecursiveItemCount,MediaSources",
        CatalogFields::Full => "PrimaryImageAspectRatio,ProviderIds,Studios,RecursiveItemCount,MediaSources",
    };
    let offset = filters.offset.unwrap_or(0);
    let start_index = page_start.unwrap_or(offset);
    let limit = filters.limit.unwrap_or(30);
    let take = match filters.max_items {
        Some(max_items) => limit.min(offset + max_items - start_index),
        None => limit,
    }
    .max(0);
    format!(
        "/Users/{user_id}/Items?ParentId={library_id}&SortBy={}&SortOrder={}&IncludeItemTypes={}&Recursive=true\
         &Fields={field_list}&ExcludeLocationTypes=Virtual&IsMissing=false&EnableImageTypes=Primary,Backdrop\
         &ImageTypeLimit=1&Limit={take}&StartIndex={start_index}&EnableTotalRecordCount=true&EnableUserData=true{}",
        filters.sort_by.as_deref().unwrap_or("DateCreated"),
        filters.sort_order.as_deref().unwrap_or("Descending"),
        catalog_item_types(filters),
        catalog_filter_params(filters),
    )
}

/// Le chemin qui COMPTE les titres d'un filtre, sans en charger un seul.
pub fn catalog_count_path(user_id: &str, library_id: &str, filters: &CatalogFilters) -> String {
    format!(
        "/Users/{user_id}/Items?ParentId={library_id}&IncludeItemTypes={}&Recursive=true\
         &ExcludeLocationTypes=Virtual&IsMissing=false&Limit=1&EnableTotalRecordCount=true\
         &EnableImages=false&EnableUserData=false&Fields={}",
        catalog_item_types(filters),
        catalog_filter_params(filters),
    )
}

/// Une page du catalogue, telle que les clients la reçoivent.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CatalogPage {
    #[serde(rename = "Items")]
    pub items: Vec<MediaItem>,
    #[serde(rename = "TotalRecordCount")]
    #[ts(type = "number")]
    pub total_record_count: i64,
    /// Les titres que Jellyfin a rendus, avant le retrait des séries vides :
    /// c'est lui qui dit où commence la page suivante.
    #[serde(rename = "_serverCount")]
    pub server_count: usize,
    /// Où commence la page suivante ; absent : tout est chargé (ou la page a
    /// été montée hors d'une lecture : `catalog_next_page` le dit alors).
    #[serde(rename = "_nextPageStart", skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_page_start: Option<i64>,
}

/// Ce qu'on garde d'une réponse : une série sans épisode n'est pas montrée.
pub fn catalog_page(items: Vec<MediaItem>, total_record_count: i64) -> CatalogPage {
    let server_count = items.len();
    CatalogPage {
        items: items
            .into_iter()
            .filter(|item| item.r#type != "Series" || item.recursive_item_count.unwrap_or(0) > 0)
            .collect(),
        total_record_count,
        server_count,
        next_page_start: None,
    }
}

/// La page lue à partir de `page_start`, avec où commence la suivante : les
/// pages se suivent, la suivante part après ce que Jellyfin a rendu
/// (`catalog_next_page` sur les pages déjà lues donne la même chose).
pub fn with_next_page(mut page: CatalogPage, filters: &CatalogFilters, page_start: Option<i64>) -> CatalogPage {
    let start = page_start.unwrap_or(filters.offset.unwrap_or(0));
    let read = start - filters.offset.unwrap_or(0) + page.server_count as i64;
    page.next_page_start = catalog_next_page(filters, page.total_record_count, &[read]);
    page
}

/// Où commence la page suivante ; `None` : tout est chargé.
pub fn catalog_next_page(filters: &CatalogFilters, total: i64, server_counts: &[i64]) -> Option<i64> {
    let offset = filters.offset.unwrap_or(0);
    let next = offset + server_counts.iter().sum::<i64>();
    let end = match filters.max_items {
        Some(max_items) => total.min(offset + max_items),
        None => total,
    };
    (next < end).then_some(next)
}
