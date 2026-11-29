//! FILTRER ET TRIER une collection EN MÉMOIRE (Ma liste, Mes favoris, une
//! saga) : recherche, type, genres, années, note, état, puis le tri choisi.
//! Portage à l'identique de `packages/api-client/src/utils/collectionFilter.ts`.
//!
//! Le tri par NOM se fait comme `localeCompare(…, { numeric, sensitivity:
//! "base" })` : le cœur décide quoi trier, l'hôte compare (`host::collation`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::TextCollation;
use crate::jellyfin::models::MediaItem;
use crate::library::search::text::matches_search;
use crate::text::js_trim;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CollectionFilterInput {
    pub search: String,
    /// « all », « Movie » ou « Series ».
    pub r#type: String,
    pub genres: Vec<String>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub rating_min: Option<f64>,
    /// `IsUnplayed`, `IsResumable` ; `null` : tous.
    pub status_filter: Option<String>,
    pub sort_by: String,
    pub sort_order: String,
}

/// Rien à filtrer ni à trier : la liste telle quelle.
fn is_neutral(filter: &CollectionFilterInput) -> bool {
    js_trim(&filter.search).encode_utf16().count() < 2
        && filter.r#type == "all"
        && filter.genres.is_empty()
        && filter.year_from.is_none()
        && filter.year_to.is_none()
        && filter.rating_min.is_none()
        && filter.status_filter.is_none()
        && (filter.sort_by == "DateCreated" || filter.sort_by.is_empty())
        && filter.sort_order != "Ascending"
}

fn matches_status(item: &MediaItem, status: Option<&str>) -> bool {
    let data = item.user_data.as_ref();
    let played = data.and_then(|d| d.played) == Some(true);
    match status {
        Some("IsUnplayed") => !played,
        Some("IsResumable") => {
            if played {
                return false;
            }
            if item.r#type == "Series" {
                return data.and_then(|d| d.play_count).unwrap_or(0) > 0;
            }
            let percent = data.and_then(|d| d.played_percentage).unwrap_or(0.0);
            data.and_then(|d| d.playback_position_ticks).unwrap_or(0) > 0 || (percent > 0.0 && percent < 100.0)
        }
        _ => true,
    }
}

/// Un nombre absent va toujours en dernier, dans les deux sens.
fn by_number(a: Option<f64>, b: Option<f64>, ascending: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering::{Equal, Greater, Less};
    match (a, b) {
        (None, None) => Equal,
        (None, Some(_)) => Greater,
        (Some(_), None) => Less,
        (Some(a), Some(b)) if ascending => a.partial_cmp(&b).unwrap_or(Equal),
        (Some(a), Some(b)) => b.partial_cmp(&a).unwrap_or(Equal),
    }
}

pub async fn filter_collection(
    context: &CoreContext,
    items: Vec<MediaItem>,
    filter: &CollectionFilterInput,
) -> Result<Vec<MediaItem>, Refusal> {
    if is_neutral(filter) {
        return Ok(items);
    }
    let query = js_trim(&filter.search);
    let searching = query.encode_utf16().count() >= 2;
    let mut kept: Vec<MediaItem> = items
        .into_iter()
        .filter(|item| {
            let year = item.production_year;
            (filter.r#type == "all" || item.r#type == filter.r#type)
                && (!searching || matches_search(&item.name, query))
                && (filter.genres.is_empty()
                    || item
                        .genres
                        .as_ref()
                        .is_some_and(|genres| genres.iter().any(|genre| filter.genres.contains(genre))))
                && filter
                    .year_from
                    .is_none_or(|from| year.is_some_and(|year| year >= from))
                && filter.year_to.is_none_or(|to| year.is_some_and(|year| year <= to))
                && filter
                    .rating_min
                    .is_none_or(|min| item.community_rating.unwrap_or(0.0) >= min)
                && matches_status(item, filter.status_filter.as_deref())
        })
        .collect();
    let ascending = filter.sort_order == "Ascending";
    match filter.sort_by.as_str() {
        "SortName" => {
            let collation = TextCollation::default().base().numeric();
            let names = kept.iter().map(|item| item.name.clone()).collect();
            let order = context
                .services
                .collate(names, &collation)
                .await
                .map_err(|error| Refusal(error.code()))?;
            let mut indices: Vec<usize> = (0..kept.len()).collect();
            // Les égaux gardent leur ordre, dans les deux sens (`Array.prototype.sort`).
            indices.sort_by(|&a, &b| {
                if ascending {
                    order.compare(a, b)
                } else {
                    order.compare(a, b).reverse()
                }
            });
            let mut slots: Vec<Option<MediaItem>> = kept.into_iter().map(Some).collect();
            kept = indices.into_iter().filter_map(|index| slots[index].take()).collect();
        }
        "ProductionYear" => kept.sort_by(|a, b| {
            by_number(
                a.production_year.map(f64::from),
                b.production_year.map(f64::from),
                ascending,
            )
        }),
        "CommunityRating" => kept.sort_by(|a, b| by_number(a.community_rating, b.community_rating, ascending)),
        // La liste arrive du plus récent au plus ancien.
        "DateCreated" if ascending => kept.reverse(),
        _ => {}
    }
    Ok(kept)
}

/// Un genre d'une collection (son nom lui sert d'identifiant).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CollectionGenre {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
}

/// Les genres des titres d'une collection, sans doublon, par ordre alphabétique.
pub async fn collection_genres(context: &CoreContext, items: &[MediaItem]) -> Result<Vec<CollectionGenre>, Refusal> {
    let mut seen: Vec<String> = Vec::new();
    for name in items.iter().flat_map(|item| item.genres.iter().flatten()) {
        if !name.is_empty() && !name.contains(',') && !seen.contains(name) {
            seen.push(name.clone());
        }
    }
    let collation = TextCollation::default().base();
    let sorted = context
        .services
        .sort_by_text(seen, String::clone, &collation)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(sorted
        .into_iter()
        .map(|name| CollectionGenre { id: name.clone(), name })
        .collect())
}
