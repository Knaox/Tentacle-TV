//! LES BIBLIOTHÈQUES du compte, lues chez Jellyfin : leur liste, leurs
//! comptes, une page de leur catalogue, leurs rangées (« Ranger par »),
//! leurs genres et leurs studios. Requêtes de
//! `packages/api-client/src/hooks/useLibrary.ts`, `useLibraryCatalog.ts` et
//! `useLibraryCatalogCounts.ts` ; le passage d'un groupe à ses filtres est
//! celui de `apps/tv/src/redesignWiring/groups/libraryRowParams.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::fetch::{Remote, join_all};
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::{LibraryView, MediaItem};
use crate::library::catalog::query::{
    CatalogFilters, CatalogPage, catalog_count_path, catalog_page, catalog_page_path, with_next_page,
};
use crate::library::destination::supported_library_views;
use crate::library::groups::library_groups::{
    GroupQuery, LibraryGroup, LibraryGroupContext, library_group_candidates, library_groups_from_counts,
};
use crate::library::groups::model::GroupMode;

/// Un titre tiré au hasard d'une bibliothèque : de quoi habiller sa tuile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryRandomItem {
    pub id: String,
    pub has_backdrop: bool,
    pub has_primary: bool,
}

/// Une bibliothèque du compte, avec son VRAI nombre de titres (films et
/// séries, sans les épisodes) et cinq titres au hasard.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryEntry {
    #[serde(flatten)]
    pub view: LibraryView,
    #[serde(rename = "_randomItems")]
    pub random_items: Vec<LibraryRandomItem>,
}

#[derive(Serialize, Deserialize)]
struct Total {
    #[serde(rename = "TotalRecordCount")]
    total: Option<i32>,
}

const TITLES_OF: [(&str, &str); 4] = [
    ("IncludeItemTypes", "Movie,Series"),
    ("Recursive", "true"),
    ("ExcludeLocationTypes", "Virtual"),
    ("IsMissing", "false"),
];

async fn enrich(remote: &Remote, mut view: LibraryView) -> LibraryEntry {
    let path = remote.user_path("Items");
    let scope = |extra: &[(&'static str, &'static str)]| -> Vec<(&str, &str)> {
        std::iter::once(("ParentId", view.id.as_str()))
            .chain(TITLES_OF)
            .chain(extra.iter().copied())
            .collect()
    };
    let count_query = scope(&[("Limit", "0"), ("EnableTotalRecordCount", "true")]);
    let random_query = scope(&[
        ("SortBy", "Random"),
        ("Limit", "5"),
        ("EnableImageTypes", "Primary,Backdrop"),
        ("ImageTypeLimit", "1"),
    ]);
    // Les deux lectures de front ; un échec laisse le compte de Jellyfin et aucune image.
    let count = remote.get::<Total>(&path, &count_query);
    let random = remote.items(&path, &random_query);
    let (count, random) = futures_pair(count, random).await;
    let random_items = random
        .unwrap_or_default()
        .into_iter()
        .map(|item| LibraryRandomItem {
            has_backdrop: item.backdrop_image_tags.as_ref().is_some_and(|tags| !tags.is_empty()),
            has_primary: item
                .image_tags
                .as_ref()
                .and_then(|tags| tags.get("Primary"))
                .is_some_and(|tag| !tag.is_empty()),
            id: item.id,
        })
        .collect();
    view.recursive_item_count = count.ok().and_then(|total| total.total).or(view.child_count);
    LibraryEntry { view, random_items }
}

/// Deux lectures de types différents, de front.
pub(crate) async fn futures_pair<A, B>(first: impl Future<Output = A>, second: impl Future<Output = B>) -> (A, B) {
    enum Either<A, B> {
        First(A),
        Second(B),
    }
    let mut both = join_all(vec![
        Box::pin(async { Either::First(first.await) }) as std::pin::Pin<Box<dyn Future<Output = Either<A, B>>>>,
        Box::pin(async { Either::Second(second.await) }),
    ])
    .await
    .into_iter();
    match (both.next(), both.next()) {
        (Some(Either::First(a)), Some(Either::Second(b))) => (a, b),
        _ => unreachable!("deux lectures, dans l'ordre"),
    }
}

#[derive(Serialize, Deserialize)]
struct Views {
    #[serde(rename = "Items")]
    items: Option<Vec<serde_json::Value>>,
}

/// Les bibliothèques du compte SANS leur enrichissement (`Views` seul : ni compte, ni titres au
/// hasard) — de quoi NOMMER une rangée de l'accueil (« Derniers ajouts — Films »). La liste
/// gardée si elle est là ; sinon `Views`, mis en commun avec celui de `libraries` s'il est en vol
/// (`net/coalesce.rs`). Jamais gardée : elle n'a pas ce que la liste gardée promet.
pub async fn library_views(remote: &Remote) -> Result<Vec<LibraryEntry>, JellyfinError> {
    if let Some(kept) = super::libraries_memo::recall(remote) {
        return Ok(kept);
    }
    let views: Views = remote.get(&remote.user_path("Views"), &[]).await?;
    Ok(supported_library_views(views.items.unwrap_or_default())
        .into_iter()
        .map(|view| LibraryEntry {
            view,
            random_items: Vec::new(),
        })
        .collect())
}

/// Les bibliothèques du compte (`/UserViews`), chacune enrichie.
pub async fn libraries(remote: &Remote) -> Result<Vec<LibraryEntry>, JellyfinError> {
    if let Some(kept) = super::libraries_memo::recall(remote) {
        return Ok(kept);
    }
    let views: Views = remote.get(&remote.user_path("Views"), &[]).await?;
    // Seules les bibliothèques que Tentacle sait montrer (D-15 : jamais la musique).
    let entries = supported_library_views(views.items.unwrap_or_default())
        .into_iter()
        .map(|view| Box::pin(enrich(remote, view)) as std::pin::Pin<Box<dyn Future<Output = LibraryEntry> + '_>>)
        .collect();
    let entries = join_all(entries).await;
    super::libraries_memo::keep(remote, &entries);
    Ok(entries)
}

/// Une page du catalogue d'une bibliothèque.
pub async fn catalog(
    remote: &Remote,
    library_id: &str,
    filters: &CatalogFilters,
    page_start: Option<i64>,
) -> Result<CatalogPage, JellyfinError> {
    let path = catalog_page_path(&remote.user_id, library_id, filters, page_start);
    let page = remote.page(&path, &[]).await?;
    Ok(with_next_page(
        catalog_page(page.items, page.total),
        filters,
        page_start,
    ))
}

/// Le nombre de titres de chaque filtre, sans en charger un seul ; `None` :
/// ce compte-là n'a pas répondu.
pub async fn counts(remote: &Remote, library_id: &str, filters: &[CatalogFilters]) -> Vec<Option<u32>> {
    let one = |filters: &CatalogFilters| {
        let path = catalog_count_path(&remote.user_id, library_id, filters);
        async move {
            let total: Total = remote.get(&path, &[]).await.ok()?;
            total.total.and_then(|count| u32::try_from(count).ok())
        }
    };
    join_all(
        filters
            .iter()
            .map(|filters| Box::pin(one(filters)) as std::pin::Pin<Box<dyn Future<Output = Option<u32>> + '_>>)
            .collect(),
    )
    .await
}

/// La page d'une rangée d'un groupe : vingt-quatre titres.
pub const GROUP_ROW_PAGE: i64 = 24;

/// Les filtres d'une question de groupe, posés sur ceux de la bibliothèque.
pub fn group_query_filters(base: &CatalogFilters, query: &GroupQuery) -> CatalogFilters {
    let mut filters = base.clone();
    if let Some(ids) = &query.genre_ids {
        filters.genre_ids = Some(ids.clone());
    }
    if let Some(years) = &query.years {
        filters.years = Some(years.iter().map(i32::to_string).collect());
    }
    if let Some(from) = query.name_from.as_ref().filter(|from| !from.is_empty()) {
        filters.name_starts_with_or_greater = Some(from.clone());
    }
    if let Some(before) = query.name_before.as_ref().filter(|before| !before.is_empty()) {
        filters.name_less_than = Some(before.clone());
    }
    if let Some(rating) = query.min_rating {
        filters.min_community_rating = Some(rating);
    }
    filters
}

/// Les filtres de la RANGÉE d'un groupe : sa page, et pour un palier de note
/// sa tranche de la liste triée par note décroissante.
pub fn group_row_filters(base: &CatalogFilters, group: &LibraryGroup) -> CatalogFilters {
    let mut filters = group_query_filters(base, &group.query);
    filters.limit = Some(GROUP_ROW_PAGE);
    if let Some(slice) = group.slice {
        filters.sort_by = Some("CommunityRating,SortName".to_owned());
        filters.sort_order = Some("Descending".to_owned());
        filters.offset = Some(i64::from(slice.offset));
        filters.max_items = Some(i64::from(slice.limit));
    }
    filters
}

/// Une rangée d'une bibliothèque rangée par groupes, et les filtres qui la chargent.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryGroupRow {
    #[serde(flatten)]
    pub group: LibraryGroup,
    pub filters: CatalogFilters,
}

/// Les rangées d'une bibliothèque (« Ranger par ») : les candidats, leurs
/// comptes lus de front, puis les rangées — jamais vides, dans leur ordre.
/// `None` : un compte n'a pas répondu (l'ordre en dépend).
pub async fn groups(
    remote: &Remote,
    library_id: &str,
    mode: GroupMode,
    context: &LibraryGroupContext,
    base: &CatalogFilters,
) -> Option<Vec<LibraryGroupRow>> {
    let candidates = library_group_candidates(mode, context);
    let questions: Vec<CatalogFilters> = candidates
        .iter()
        .map(|candidate| group_query_filters(base, &candidate.query))
        .collect();
    let counted = counts(remote, library_id, &questions).await;
    let groups = library_groups_from_counts(mode, &candidates, &counted)?;
    Some(
        groups
            .into_iter()
            .map(|group| LibraryGroupRow {
                filters: group_row_filters(base, &group),
                group,
            })
            .collect(),
    )
}

/// Un genre ou un studio d'une bibliothèque.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct LibraryFacet {
    #[serde(rename = "Id", default)]
    pub id: String,
    #[serde(rename = "Name", default)]
    pub name: String,
}

async fn facets(remote: &Remote, path: &str, query: &[(&str, &str)]) -> Result<Vec<LibraryFacet>, JellyfinError> {
    Ok(remote
        .items(path, query)
        .await?
        .into_iter()
        .map(|item: MediaItem| LibraryFacet {
            id: item.id,
            name: item.name,
        })
        .collect())
}

pub async fn genres(remote: &Remote, library_id: &str) -> Result<Vec<LibraryFacet>, JellyfinError> {
    let query = [
        ("ParentId", library_id),
        ("UserId", remote.user_id.as_str()),
        ("Fields", "PrimaryImageAspectRatio"),
    ];
    facets(remote, "/Genres", &query).await
}

pub async fn studios(remote: &Remote, library_id: &str) -> Result<Vec<LibraryFacet>, JellyfinError> {
    facets(
        remote,
        "/Studios",
        &[("ParentId", library_id), ("UserId", remote.user_id.as_str())],
    )
    .await
}
