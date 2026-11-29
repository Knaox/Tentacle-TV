//! « DERNIERS AJOUTS » d'une bibliothèque, lus chez Jellyfin. Requêtes de
//! `packages/api-client/src/hooks/useLatestItems.ts` ; en direct, le balayage
//! et le regroupement que fait le serveur Tentacle
//! (`apps/backend/src/latestAdditions/latestRequest.ts`,
//! `routes/jellyfinProxy/latestAdditions.ts`) sont faits ICI, par la même règle.
//!
//! Par le RELAIS du serveur Tentacle : la requête d'aujourd'hui, que SON proxy
//! regroupe (ou relaie telle quelle s'il est d'avant) ; le client regroupe
//! alors les épisodes qui se suivent. Par la route DIRECTE — session sans
//! serveur, ou Jellyfin joint d'ici à côté d'un serveur (personne ne regroupe
//! alors pour nous) : même requête pour une bibliothèque de films ; pour les
//! autres, le cœur balaie les ajouts, en fait des cartes, lit leurs titres. Les
//! cartes sont les mêmes par les deux routes (décision 4 du 13/11) : la règle
//! du serveur et celle du cœur sont à parité (`latestGrouping.parity.test.ts`).
//! Un repli sur le relais en plein balayage ne change rien : le proxy ne
//! reconnaît que la requête de la rangée, pas celles du balayage.

use super::fetch::Remote;
use super::home::{FIELDS, IMAGE_TYPES, home_limits};
use crate::jellyfin::JellyfinError;
use crate::jellyfin::JellyfinRoute;
use crate::jellyfin::models::MediaItem;
use crate::library::home::latest::group_latest_by_runs;
use crate::library::home::latest_plan::{LatestCard, assemble_latest_items, latest_card_ids, plan_latest_cards};

/// Les cartes d'une rangée « Derniers ajouts ».
pub const LATEST_ROW_CARDS: usize = 20;
const LATEST_ROW_LIMIT: &str = "20";
/// Le balayage : des pages de 500 ajouts, quatre au plus.
pub const LATEST_SCAN_PAGE: usize = 500;
pub const LATEST_SCAN_PAGES: usize = 4;

const EPISODE_FIELDS: &str = "PrimaryImageAspectRatio,SeriesName,SeriesId,ParentIndexNumber,IndexNumber,MediaSources";

/// Ce que la rangée demande, d'après le type de la bibliothèque.
struct LatestQuery<'a> {
    parent_id: &'a str,
    /// Une bibliothèque de séries : on lit ses ÉPISODES.
    episodes: bool,
    /// Une bibliothèque de films : ses films, rien à regrouper.
    movies: bool,
    limit: &'a str,
}

impl LatestQuery<'_> {
    fn fields(&self) -> &'static str {
        if self.episodes { EPISODE_FIELDS } else { FIELDS }
    }
}

/// La requête d'aujourd'hui, telle que le client l'envoie.
async fn plain(remote: &Remote, query: &LatestQuery<'_>) -> Result<Vec<MediaItem>, JellyfinError> {
    let mut params = vec![("ParentId", query.parent_id), ("Recursive", "true")];
    if query.episodes {
        params.push(("IncludeItemTypes", "Episode"));
    } else if query.movies {
        params.push(("IncludeItemTypes", "Movie"));
    }
    params.extend([
        ("SortBy", "DateCreated"),
        ("SortOrder", "Descending"),
        ("Limit", query.limit),
        ("Fields", query.fields()),
        ("EnableImageTypes", IMAGE_TYPES),
        ("ImageTypeLimit", "1"),
        ("EnableUserData", "true"),
    ]);
    remote.items(&remote.user_path("Items"), &params).await
}

/// Une page du balayage : les ajouts du plus récent au plus ancien, sans rien
/// de ce qui se dessine (ni image, ni données du compte).
async fn scan_page(remote: &Remote, query: &LatestQuery<'_>, start: usize) -> Result<Vec<MediaItem>, JellyfinError> {
    let page = LATEST_SCAN_PAGE.to_string();
    let start_index = start.to_string();
    let types = if query.episodes {
        "Episode,Season,Series"
    } else {
        "Movie,Series,Season,Episode"
    };
    let mut params = vec![
        ("userId", remote.user_id.as_str()),
        ("ParentId", query.parent_id),
        ("Recursive", "true"),
        ("SortBy", "DateCreated"),
        ("SortOrder", "Descending"),
        ("Limit", page.as_str()),
        ("Fields", "DateCreated"),
        ("EnableImages", "false"),
        ("EnableUserData", "false"),
        ("EnableTotalRecordCount", "false"),
        ("ExcludeLocationTypes", "Virtual"),
        ("IncludeItemTypes", types),
    ];
    if start > 0 {
        params.push(("StartIndex", start_index.as_str()));
    }
    remote.items("/Items", &params).await
}

/// Le plan de la rangée ; `None` : la première page n'a pas répondu (on
/// retombe sur la requête ordinaire). Une page suivante qui échoue garde le
/// plan déjà fait.
async fn scan(remote: &Remote, query: &LatestQuery<'_>) -> Option<Vec<LatestCard>> {
    let mut scanned: Vec<MediaItem> = Vec::new();
    let mut plan = Vec::new();
    for page in 0..LATEST_SCAN_PAGES {
        let items = match scan_page(remote, query, page * LATEST_SCAN_PAGE).await {
            Ok(items) => items,
            Err(_) if page == 0 => return None,
            Err(_) => return Some(plan),
        };
        let last_page = items.len() < LATEST_SCAN_PAGE;
        scanned.extend(items);
        plan = plan_latest_cards(&scanned, LATEST_ROW_CARDS, remote.display_missing_episodes);
        if plan.len() >= LATEST_ROW_CARDS || last_page {
            break;
        }
    }
    Some(plan)
}

/// Les titres des cartes, avec ce que la rangée demande pour les dessiner.
async fn details(remote: &Remote, query: &LatestQuery<'_>, ids: &[String]) -> Result<Vec<MediaItem>, JellyfinError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids = ids.join(",");
    remote
        .items(
            "/Items",
            &[
                ("userId", remote.user_id.as_str()),
                ("Ids", ids.as_str()),
                ("EnableTotalRecordCount", "false"),
                ("Fields", query.fields()),
                ("EnableImageTypes", IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Le regroupement fait par le cœur ; `None` : à défaut, la requête ordinaire.
async fn grouped(remote: &Remote, query: &LatestQuery<'_>) -> Option<Vec<MediaItem>> {
    let plan = scan(remote, query).await?;
    let details = details(remote, query, &latest_card_ids(&plan)).await.ok()?;
    Some(assemble_latest_items(&plan, &details))
}

/// La rangée « Derniers ajouts » d'une bibliothèque.
pub async fn latest(
    remote: &Remote,
    parent_id: &str,
    collection_type: Option<&str>,
    data_saver: bool,
) -> Result<Vec<MediaItem>, JellyfinError> {
    let episodes = collection_type == Some("tvshows");
    let query = LatestQuery {
        parent_id,
        episodes,
        movies: collection_type == Some("movies"),
        limit: if episodes {
            home_limits(data_saver).latest_episodes
        } else {
            LATEST_ROW_LIMIT
        },
    };
    // Par la route directe, personne ne regroupe pour nous — sauf une
    // bibliothèque de films, qui n'a rien à regrouper.
    let by_core = remote.jellyfin.access().route == JellyfinRoute::Direct && !query.movies;
    let items = match by_core {
        true => match grouped(remote, &query).await {
            Some(items) => items,
            None => plain(remote, &query).await?,
        },
        false => plain(remote, &query).await?,
    };
    // Face à un serveur d'avant (ou au repli) : les épisodes qui se suivent en une carte.
    Ok(if episodes {
        group_latest_by_runs(&items, LATEST_ROW_CARDS)
    } else {
        items
    })
}
