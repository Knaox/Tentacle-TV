//! LA FICHE d'un titre, lue chez Jellyfin : le titre, ses saisons, ses
//! épisodes, l'épisode à lancer, ses voisins, le contenu d'une collection.
//! Requêtes de `packages/api-client/src/hooks/useLibrary.ts`, `useSeasons.ts`
//! et `useWatchState.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fetch::Remote;
use crate::context::CoreContext;
use crate::jellyfin::JellyfinError;
use crate::jellyfin::models::MediaItem;
use crate::library::detail::watch_state::{NextEpisodeResult, get_next_episode};

/// Ce que la fiche demande d'un titre (`MEDIA_ITEM_FIELDS`).
pub const MEDIA_ITEM_FIELDS: &str = "Overview,Genres,Taglines,MediaSources,MediaStreams,People,Studios,ProviderIds,Chapters,ParentId,Trickplay,RemoteTrailers,SeriesId,SeasonId,Status";
pub const SEASON_FIELDS: &str =
    "PrimaryImageAspectRatio,RemoteTrailers,RecursiveItemCount,SpecialFeatureCount,LocalTrailerCount";

pub async fn item(remote: &Remote, item_id: &str) -> Result<MediaItem, JellyfinError> {
    remote
        .get(
            &remote.user_path(&format!("Items/{item_id}")),
            &[("Fields", MEDIA_ITEM_FIELDS), ("EnableUserData", "true")],
        )
        .await
}

/// Les derniers titres lus en entier : leur chemin (compte compris), quand, et ce que Jellyfin en a dit. Quelques-uns : un
/// épisode se lit avec sa série.
#[derive(Default)]
struct LastTitles(Vec<(String, u64, Value)>);

const LAST_TITLES: usize = 4;

/// Ce qui ne bouge pas dans un titre (chapitres, planches) se relit de la fiche qu'on vient d'ouvrir.
const LAST_TITLE_MS: u64 = 60_000;

/// Un titre tel que sa fiche ET ses gestes le lisent, `CanDelete` compris : les deux se demandent au même toucher, et deux
/// demandes ÉGALES en vol n'en font qu'une (`net/coalesce.rs`). À un champ près, elles partaient toutes les deux.
pub async fn whole_title(context: &CoreContext, remote: &Remote, item_id: &str) -> Result<Value, JellyfinError> {
    let path = remote.user_path(&format!("Items/{item_id}"));
    let fields = format!("{MEDIA_ITEM_FIELDS},CanDelete");
    let title: Value = remote
        .get(&path, &[("Fields", fields.as_str()), ("EnableUserData", "true")])
        .await?;
    let now = context.host.clock.monotonic_ms();
    context.with_state(|last: &mut LastTitles| {
        last.0.retain(|(known, _, _)| *known != path);
        last.0.insert(0, (path, now, title.clone()));
        last.0.truncate(LAST_TITLES);
    });
    Ok(title)
}

/// Un titre pour ce qui n'y lit que du DURABLE : celui de la fiche ouverte à l'instant, sinon une demande. Ni reprise, ni
/// « vu », ni favori ne se lisent ici.
pub async fn lasting_title(context: &CoreContext, remote: &Remote, item_id: &str) -> Result<MediaItem, JellyfinError> {
    let path = remote.user_path(&format!("Items/{item_id}"));
    let now = context.host.clock.monotonic_ms();
    let known = context.read_state(|last: &LastTitles| {
        let mut fresh = last
            .0
            .iter()
            .filter(|(_, at, _)| now.saturating_sub(*at) < LAST_TITLE_MS);
        let (_, _, title) = fresh.find(|(known, _, _)| *known == path)?;
        serde_json::from_value(title.clone()).ok()
    });
    match known {
        Some(title) => Ok(title),
        None => item(remote, item_id).await,
    }
}

pub async fn seasons(remote: &Remote, series_id: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &format!("/Shows/{series_id}/Seasons"),
            &[("userId", &remote.user_id), ("Fields", SEASON_FIELDS)],
        )
        .await
}

/// Ce qu'on lit des épisodes d'une saison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum EpisodeDetail {
    /// La liste légère : résumé et image, de quoi dessiner la rangée.
    #[default]
    Lite,
    /// Les sources seules (qualité, versions), sans image ni données du compte.
    Sources,
    /// Tout : résumé, sources et flux.
    Full,
}

pub async fn season_episodes(
    remote: &Remote,
    series_id: &str,
    season_id: &str,
    detail: EpisodeDetail,
) -> Result<Vec<MediaItem>, JellyfinError> {
    let mut query = vec![("SeasonId", season_id), ("userId", remote.user_id.as_str())];
    query.extend(match detail {
        EpisodeDetail::Lite => vec![
            ("Fields", "Overview,PrimaryImageAspectRatio"),
            ("EnableUserData", "true"),
        ],
        EpisodeDetail::Sources => vec![
            ("Fields", "MediaSources"),
            ("EnableImages", "false"),
            ("EnableUserData", "false"),
        ],
        // Les planches : un épisode entamé montre l'instant où l'on s'est arrêté.
        EpisodeDetail::Full => vec![
            (
                "Fields",
                "Overview,PrimaryImageAspectRatio,MediaSources,MediaStreams,Trickplay",
            ),
            ("EnableUserData", "true"),
        ],
    });
    remote.items(&format!("/Shows/{series_id}/Episodes"), &query).await
}

/// Tous les épisodes d'une série, avec leurs sources.
pub async fn series_episodes(remote: &Remote, series_id: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &format!("/Shows/{series_id}/Episodes"),
            &[
                ("userId", remote.user_id.as_str()),
                ("Fields", "Overview,PrimaryImageAspectRatio,MediaSources,MediaStreams"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// L'épisode à lancer d'une série : ses épisodes (sans les spéciaux), dans
/// l'ordre des saisons — un épisode sans saison va au bout —, puis la règle.
pub async fn series_watch_state(remote: &Remote, series_id: &str) -> Result<NextEpisodeResult, JellyfinError> {
    let mut episodes = remote
        .items(
            &format!("/Shows/{series_id}/Episodes"),
            &[
                ("userId", remote.user_id.as_str()),
                ("enableImages", "false"),
                ("enableUserData", "true"),
            ],
        )
        .await?;
    episodes.retain(|episode| episode.parent_index_number != Some(0));
    episodes.sort_by_key(|episode| {
        (
            episode.parent_index_number.map_or(i64::MAX, i64::from),
            episode.index_number.unwrap_or(0),
        )
    });
    Ok(get_next_episode(&episodes))
}

/// Les titres proches : ceux de la même bibliothèque s'il y en a, douze au plus.
pub async fn similar(remote: &Remote, item_id: &str, parent_id: Option<&str>) -> Result<Vec<MediaItem>, JellyfinError> {
    let items = remote
        .items(
            &format!("/Items/{item_id}/Similar"),
            &[
                ("userId", remote.user_id.as_str()),
                ("Limit", "24"),
                ("Fields", "Overview,PrimaryImageAspectRatio,ParentId,MediaSources"),
                ("EnableImageTypes", "Primary,Backdrop"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await?;
    let same_library: Vec<MediaItem> = match parent_id.filter(|id| !id.is_empty()) {
        Some(parent_id) => items
            .iter()
            .filter(|item| item.parent_id.as_deref() == Some(parent_id))
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let mut kept = if same_library.is_empty() { items } else { same_library };
    kept.truncate(12);
    Ok(kept)
}

/// Le contenu d'une collection, du plus ancien au plus récent.
pub async fn collection_items(remote: &Remote, box_set_id: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    remote
        .items(
            &remote.user_path("Items"),
            &[
                ("ParentId", box_set_id),
                ("SortBy", "PremiereDate,SortName"),
                ("SortOrder", "Ascending"),
                ("Fields", "Overview,PrimaryImageAspectRatio,MediaSources"),
                ("EnableImageTypes", "Primary,Backdrop"),
                ("ImageTypeLimit", "1"),
                ("EnableUserData", "true"),
            ],
        )
        .await
}

/// « Fait partie de » (`useIncludedInCollections`) : les collections de la bibliothèque qui contiennent ce
/// titre (`/Items/{id}/Collections`, Jellyfin 12.0+). Un serveur plus ancien n'a pas la route (404), un
/// serveur Tentacle peut ne pas la laisser passer (403) : aucune collection, sans erreur.
pub async fn included_in(remote: &Remote, item_id: &str) -> Result<Vec<MediaItem>, JellyfinError> {
    let answer = remote
        .get::<serde_json::Value>(
            &format!("/Items/{item_id}/Collections"),
            &[
                ("userId", remote.user_id.as_str()),
                ("Fields", "PrimaryImageAspectRatio"),
                ("EnableImageTypes", "Primary,Backdrop"),
                ("ImageTypeLimit", "1"),
            ],
        )
        .await;
    let body = match answer {
        Ok(body) => body,
        Err(JellyfinError::NotFound | JellyfinError::Forbidden) => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    // Une liste nue ou `{ Items: […] }`, selon la version.
    let items = body.get("Items").unwrap_or(&body);
    serde_json::from_value(items.clone()).map_err(|_| JellyfinError::Unreadable)
}
