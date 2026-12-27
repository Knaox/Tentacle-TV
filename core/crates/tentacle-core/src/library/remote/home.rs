//! LES RANGÉES DE L'ACCUEIL, lues chez Jellyfin — « Reprendre », « Prochains
//! épisodes », « Déjà vu », les titres mis en avant. Les requêtes sont celles
//! de `packages/api-client/src/hooks/useHome.ts` et `useNextUpSuccessors.ts`,
//! paramètre pour paramètre ; les règles qui en font des rangées sont celles
//! de `home::next_up`.

use std::collections::BTreeMap;

use super::fetch::{Remote, join_all};
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::MediaItem;
use crate::library::home::next_up::{NextUpSources, assemble_next_up, dedup_resume_by_series, find_stale_suggestions};

/// Ce qu'une carte de l'accueil demande d'un titre (`FIELDS`).
pub const FIELDS: &str = "Overview,Genres,PrimaryImageAspectRatio,MediaSources,ProviderIds";
/// Les images d'une carte (`IMAGE_OPTS`).
pub const IMAGE_TYPES: &str = "Primary,Backdrop,Thumb";
/// Les images d'une carte qui peut monter à la bannière (`HERO_IMAGE_OPTS`).
pub const HERO_IMAGE_TYPES: &str = "Primary,Backdrop,Thumb,Logo";

/// Les fenêtres de l'accueil : normales, ou réduites par l'économie de données.
pub struct HomeLimits {
    pub unwatched: &'static str,
    pub engaged: &'static str,
    pub latest_episodes: &'static str,
}

pub fn home_limits(data_saver: bool) -> HomeLimits {
    if data_saver {
        HomeLimits {
            unwatched: "60",
            engaged: "80",
            latest_episodes: "40",
        }
    } else {
        HomeLimits {
            unwatched: "250",
            engaged: "300",
            latest_episodes: "100",
        }
    }
}

/// « Reprendre » : ce que Jellyfin dit en cours, sans titre vu, un épisode par série.
pub async fn resume(remote: &Remote) -> Result<Vec<MediaItem>, JellyfinError> {
    let fields = format!("{FIELDS},Trickplay");
    let items = remote
        .items(
            &remote.user_path("Items/Resume"),
            &[
                ("Limit", "12"),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Episode"),
                ("Fields", &fields),
                ("MediaTypes", "Video"),
                ("EnableImageTypes", HERO_IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await?;
    let shown = dedup_resume_by_series(&items);
    // Ce que l'en ligne montre devient l'INSTANTANÉ de « Reprendre » hors ligne (vague 4I, I-12).
    crate::offline::resume_snapshot::remember(&remote.context, &remote.user_id, &shown);
    super::home_resume::remember(&remote.context, &remote.user_id, &shown);
    Ok(shown)
}

/// Les suggestions de Jellyfin (`/Shows/NextUp`).
async fn next_up_primary(remote: &Remote) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            "/Shows/NextUp",
            &[
                ("userId", &remote.user_id),
                ("Limit", "12"),
                ("DisableFirstEpisode", "true"),
                ("EnableResumable", "false"),
                ("Fields", FIELDS),
                ("EnableImageTypes", IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Les champs d'un épisode carte (`useNextUpSuccessors.ts`).
const EPISODE_FIELDS: &str = "PrimaryImageAspectRatio,MediaSources";

/// Le vivier des épisodes non vus, dans l'ordre des saisons — SANS `MediaSources` (D-32) : sur
/// 250 épisodes, ce champ coûtait chez Damien 1,2 Mo et une seconde de calcul à Jellyfin (1,7 Mo,
/// 1 346 ms ; sans lui 0,5 Mo, ~330 ms), pour les douze cartes au plus qui en sortent. Elles le
/// reçoivent après le montage (`with_media_sources`) : la rangée est la même.
async fn unwatched_episodes(remote: &Remote, limit: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("IncludeItemTypes", "Episode"),
                ("Filters", "IsUnplayed"),
                ("Recursive", "true"),
                ("SortBy", "ParentIndexNumber,IndexNumber"),
                ("Limit", limit),
                ("Fields", "PrimaryImageAspectRatio"),
                ("EnableImageTypes", IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Les épisodes vus, du plus récent au plus ancien : l'engagement.
async fn engaged_episodes(remote: &Remote, limit: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("IncludeItemTypes", "Episode"),
                ("Filters", "IsPlayed"),
                ("Recursive", "true"),
                ("SortBy", "DatePlayed"),
                ("SortOrder", "Descending"),
                ("Limit", limit),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Le successeur d'une suggestion périmée : le premier épisode après l'ancre
/// qui n'est pas vu, parmi les quatre qui la suivent ; un échec : aucun.
async fn successor(remote: &Remote, series_id: &str, anchor_id: &str) -> Option<MediaItem> {
    let path = format!("/Shows/{series_id}/Episodes");
    let episodes = remote
        .items(
            &path,
            &[
                ("userId", &remote.user_id),
                ("startItemId", anchor_id),
                ("limit", "4"),
                ("Fields", EPISODE_FIELDS),
                ("EnableImageTypes", IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
        .ok()?;
    episodes.into_iter().find(|episode| {
        episode.id != anchor_id && episode.user_data.as_ref().and_then(|data| data.played) != Some(true)
    })
}

/// « Prochains épisodes » : les quatre lectures de `useNextUp` menées de
/// front, les successeurs des suggestions périmées, puis le montage. Seul un
/// échec des suggestions de Jellyfin est un échec : le reste manque sans bruit.
pub async fn next_up(remote: &Remote, data_saver: bool) -> Result<Vec<MediaItem>, JellyfinError> {
    let limits = home_limits(data_saver);
    let mut answers = join_all(vec![
        Box::pin(next_up_primary(remote)),
        Box::pin(unwatched_episodes(remote, limits.unwatched)),
        Box::pin(engaged_episodes(remote, limits.engaged)),
        Box::pin(resume(remote)),
    ])
    .await
    .into_iter();
    let mut next = || answers.next().unwrap_or(Err(JellyfinError::Unreadable));
    let primary = next()?;
    let (unwatched, engaged, resumed) = (next().ok(), next().ok(), next().ok());

    let stale = find_stale_suggestions(&primary, engaged.as_deref().unwrap_or(&[]), 4);
    let found = join_all(
        stale
            .iter()
            .map(|suggestion| {
                Box::pin(successor(remote, &suggestion.series_id, &suggestion.anchor.id)) as std::pin::Pin<Box<_>>
            })
            .collect(),
    )
    .await;
    let successors: BTreeMap<String, Option<MediaItem>> = stale
        .iter()
        .map(|suggestion| suggestion.series_id.clone())
        .zip(found)
        .collect();

    let row = assemble_next_up(&NextUpSources {
        primary: Some(&primary),
        unwatched: unwatched.as_deref(),
        engaged: engaged.as_deref(),
        successors: &successors,
        resume: resumed.as_deref(),
    });
    Ok(with_media_sources(remote, row).await)
}

/// Les cartes venues du vivier (lu sans `MediaSources`) reçoivent leurs sources — badges de
/// qualité, vignette de reprise — par UNE lecture de leurs identifiants ; un échec les laisse
/// telles quelles (les badges se lisent alors comme ceux d'une grille).
async fn with_media_sources(remote: &Remote, row: Vec<MediaItem>) -> Vec<MediaItem> {
    let missing: Vec<&str> = row
        .iter()
        .filter(|item| item.media_sources.is_none())
        .map(|item| item.id.as_str())
        .collect();
    if missing.is_empty() {
        return row;
    }
    let ids = missing.join(",");
    let query = [
        ("Ids", ids.as_str()),
        ("Fields", EPISODE_FIELDS),
        ("EnableImageTypes", IMAGE_TYPES),
        ("ImageTypeLimit", "1"),
        ("EnableUserData", "true"),
    ];
    let Ok(full) = remote.items(&remote.user_path("Items"), &query).await else {
        return row;
    };
    row.into_iter()
        .map(|item| match full.iter().find(|read| read.id == item.id) {
            Some(read) => read.clone(),
            None => item,
        })
        .collect()
}

/// « Déjà vu » : les seize derniers titres vus.
pub async fn watched(remote: &Remote) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("SortBy", "DatePlayed"),
                ("SortOrder", "Descending"),
                ("Limit", "16"),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Episode"),
                ("Filters", "IsPlayed"),
                ("Fields", FIELDS),
                ("EnableImageTypes", IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// Les titres mis en avant : cinq au hasard, qui ont un fond.
pub async fn featured(remote: &Remote) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("SortBy", "Random"),
                ("Limit", "5"),
                ("Recursive", "true"),
                ("IncludeItemTypes", "Movie,Series"),
                ("Fields", "Overview,Genres,Taglines,MediaSources"),
                ("HasBackdrop", "true"),
                ("EnableImageTypes", HERO_IMAGE_TYPES),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}
