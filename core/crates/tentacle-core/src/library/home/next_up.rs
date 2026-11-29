//! « Reprendre » et « Prochains épisodes » — ce que l'accueil en montre.
//! Portage à l'identique de `packages/api-client/src/utils/mediaFilters.ts`,
//! et du MONTAGE de `useNextUp` (`hooks/useHome.ts`).
//!
//! Jellyfin propose un prochain épisode par série (`/Shows/NextUp`), mais il
//! se trompe quand on a sauté des épisodes : l'ANCRE d'une série est le
//! dernier épisode vu (par date), et une suggestion qui ne la dépasse pas est
//! périmée — on lui cherche son successeur.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;

/// L'identifiant de la série d'un titre, s'il n'est pas vide.
fn series_id(item: &MediaItem) -> Option<&str> {
    item.series_id.as_deref().filter(|id| !id.is_empty())
}

/// L'identifiant de la série d'un ÉPISODE.
fn episode_series_id(item: &MediaItem) -> Option<&str> {
    if item.r#type == "Episode" {
        series_id(item)
    } else {
        None
    }
}

fn is_played(item: &MediaItem) -> bool {
    item.user_data.as_ref().and_then(|data| data.played) == Some(true)
}

/// Le rang d'un épisode dans sa série : saison × 1000 + épisode.
fn episode_order(episode: &MediaItem) -> i64 {
    i64::from(episode.parent_index_number.unwrap_or(0)) * 1000 + i64::from(episode.index_number.unwrap_or(0))
}

/// L'ancre de chaque série : son épisode vu le plus récemment (les épisodes
/// arrivent triés par date de lecture décroissante), dans l'ordre d'engagement.
pub fn build_watch_anchors(engaged_episodes: &[MediaItem]) -> Vec<(&str, &MediaItem)> {
    let mut anchors: Vec<(&str, &MediaItem)> = Vec::new();
    for episode in engaged_episodes {
        if let Some(id) = series_id(episode)
            && !anchors.iter().any(|(known, _)| *known == id)
        {
            anchors.push((id, episode));
        }
    }
    anchors
}

fn anchor_of<'a>(anchors: &[(&str, &'a MediaItem)], id: &str) -> Option<&'a MediaItem> {
    anchors
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, anchor)| *anchor)
}

/// Pour chaque série engagée, son premier épisode non vu APRÈS l'ancre.
pub fn build_smart_next_up(unwatched: &[MediaItem], engaged_episodes: &[MediaItem], limit: usize) -> Vec<MediaItem> {
    let mut out = Vec::new();
    for (id, anchor) in build_watch_anchors(engaged_episodes) {
        let next = unwatched
            .iter()
            .filter(|episode| series_id(episode) == Some(id))
            .find(|episode| episode_order(episode) > episode_order(anchor));
        if let Some(next) = next {
            out.push(next.clone());
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

/// Une suggestion de Jellyfin qui ne dépasse pas l'ancre de sa série.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StaleSuggestion {
    pub series_id: String,
    pub suggested: MediaItem,
    pub anchor: MediaItem,
}

pub fn find_stale_suggestions(
    items: &[MediaItem],
    engaged_episodes: &[MediaItem],
    limit: usize,
) -> Vec<StaleSuggestion> {
    let anchors = build_watch_anchors(engaged_episodes);
    let mut out = Vec::new();
    for item in items {
        let Some(id) = episode_series_id(item) else { continue };
        let Some(anchor) = anchor_of(&anchors, id) else {
            continue;
        };
        if episode_order(item) > episode_order(anchor) {
            continue;
        }
        out.push(StaleSuggestion {
            series_id: id.to_owned(),
            suggested: item.clone(),
            anchor: anchor.clone(),
        });
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// Les suggestions de Jellyfin, les périmées remplacées par leur successeur —
/// ou retirées tant qu'il n'est pas connu (ou qu'il n'y en a pas).
pub fn realign_next_up(
    items: &[MediaItem],
    engaged_episodes: &[MediaItem],
    successors: &BTreeMap<String, Option<MediaItem>>,
) -> Vec<MediaItem> {
    let anchors = build_watch_anchors(engaged_episodes);
    let mut out = Vec::new();
    for item in items {
        let stale = episode_series_id(item).and_then(|id| {
            anchor_of(&anchors, id)
                .filter(|anchor| episode_order(item) <= episode_order(anchor))
                .map(|_| id)
        });
        match stale {
            None => out.push(item.clone()),
            Some(id) => out.extend(successors.get(id).cloned().flatten()),
        }
    }
    out
}

/// « Reprendre » : jamais un titre déjà vu, un seul épisode par série.
pub fn dedup_resume_by_series(items: &[MediaItem]) -> Vec<MediaItem> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for item in items {
        if is_played(item) {
            continue;
        }
        if let Some(id) = episode_series_id(item) {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
        }
        out.push(item.clone());
    }
    out
}

/// Une série déjà dans « Reprendre » n'est pas répétée dans « Prochains épisodes ».
pub fn filter_next_up_against_resume(next_up: &[MediaItem], resume: &[MediaItem]) -> Vec<MediaItem> {
    let in_progress: Vec<&str> = resume
        .iter()
        .filter(|item| !is_played(item))
        .filter_map(episode_series_id)
        .collect();
    next_up
        .iter()
        .filter(|item| !episode_series_id(item).is_some_and(|id| in_progress.contains(&id)))
        .cloned()
        .collect()
}

/// Ce que le montage de « Prochains épisodes » reçoit ; `None` : la requête
/// n'a pas encore répondu.
pub struct NextUpSources<'a> {
    /// `/Shows/NextUp`.
    pub primary: Option<&'a [MediaItem]>,
    /// Le vivier des épisodes non vus.
    pub unwatched: Option<&'a [MediaItem]>,
    /// Les épisodes vus, du plus récent au plus ancien.
    pub engaged: Option<&'a [MediaItem]>,
    /// Le successeur de chaque suggestion périmée, par série.
    pub successors: &'a BTreeMap<String, Option<MediaItem>>,
    /// « Reprendre », déjà dédoublonné.
    pub resume: Option<&'a [MediaItem]>,
}

pub const NEXT_UP_ROW_MAX: usize = 12;
const NEXT_UP_SUPPLEMENT_MAX: usize = 24;

/// La rangée « Prochains épisodes » — le montage de `useNextUp` : les
/// suggestions réalignées, le supplément des séries que Jellyfin a oubliées,
/// le tout dans l'ordre d'engagement, sans les séries déjà dans « Reprendre ».
pub fn assemble_next_up(sources: &NextUpSources<'_>) -> Vec<MediaItem> {
    let engaged = sources.engaged.unwrap_or(&[]);
    let mut merged = realign_next_up(sources.primary.unwrap_or(&[]), engaged, sources.successors);
    if let (Some(unwatched), Some(engaged)) = (sources.unwatched, sources.engaged)
        && !unwatched.is_empty()
    {
        let covered: Vec<String> = merged.iter().filter_map(episode_series_id).map(str::to_owned).collect();
        let supplementary = build_smart_next_up(unwatched, engaged, NEXT_UP_SUPPLEMENT_MAX)
            .into_iter()
            .filter(|item| series_id(item).is_some_and(|id| !covered.iter().any(|known| known == id)));
        merged.extend(supplementary);
    }
    // Le rang d'engagement d'une série ; inconnue (ou pas une série) : en dernier.
    // Sans la liste d'engagement, aucun rang : l'ordre reçu est gardé.
    let ranks = build_watch_anchors(sources.engaged.unwrap_or(&[]));
    let rank_of = |item: &MediaItem| {
        series_id(item)
            .and_then(|id| ranks.iter().position(|(known, _)| *known == id))
            .unwrap_or(usize::MAX)
    };
    merged.sort_by_key(rank_of);
    let mut filtered = filter_next_up_against_resume(&merged, sources.resume.unwrap_or(&[]));
    filtered.truncate(NEXT_UP_ROW_MAX);
    filtered
}
