//! L'ÉTAT DE VISIONNAGE d'un titre et d'une série : vu, entamé, et l'épisode
//! à lancer. Portage à l'identique de `packages/shared/src/watchState.ts` (et
//! de `utils/episodeCode.ts`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::iso_date::parse_iso_ms;
use crate::jellyfin::models::{MediaItem, UserItemData};
use crate::library::js_num::js_round;

pub const TICKS_PER_SECOND: i64 = 10_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WatchStatus {
    Unwatched,
    InProgress,
    Watched,
}

pub fn get_watch_status(user_data: Option<&UserItemData>) -> WatchStatus {
    match user_data {
        None => WatchStatus::Unwatched,
        Some(data) if data.played == Some(true) => WatchStatus::Watched,
        Some(data) if data.playback_position_ticks.unwrap_or(0) > 0 => WatchStatus::InProgress,
        Some(_) => WatchStatus::Unwatched,
    }
}

fn position_of(item: &MediaItem) -> i64 {
    item.user_data
        .as_ref()
        .and_then(|data| data.playback_position_ticks)
        .unwrap_or(0)
}

/// L'avancement d'un titre, de 0 à 100.
pub fn get_progress_percent(item: &MediaItem) -> f64 {
    let position = position_of(item);
    let duration = item.run_time_ticks.unwrap_or(0);
    if duration <= 0 || position <= 0 {
        return 0.0;
    }
    js_round(position as f64 / duration as f64 * 100.0).min(100.0)
}

/// « 1:02:03 », ou « 2:03 » sous l'heure.
pub fn format_position(ticks: i64) -> String {
    let total_seconds = ticks.div_euclid(TICKS_PER_SECOND);
    let (hours, minutes, seconds) = (total_seconds / 3600, total_seconds % 3600 / 60, total_seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// L'épisode à lancer d'une série, et pourquoi.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum NextEpisodeResult {
    /// Tout est vu ; `first` : le premier épisode, pour revoir.
    Completed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        first: Option<Box<MediaItem>>,
    },
    Start {
        episode: Box<MediaItem>,
    },
    #[serde(rename_all = "camelCase")]
    Continue {
        episode: Box<MediaItem>,
        #[ts(type = "number")]
        position_ticks: i64,
    },
    Next {
        episode: Box<MediaItem>,
    },
}

/// L'heure de la dernière lecture d'un épisode ; inconnue ou illisible : 0.
fn played_at(episode: &MediaItem) -> i64 {
    episode
        .user_data
        .as_ref()
        .and_then(|data| data.last_played_date.as_deref())
        .and_then(parse_iso_ms)
        .unwrap_or(0)
}

/// Le plus récemment lu ; à égalité, le DERNIER de la liste.
fn most_recent(indices: &[usize], episodes: &[MediaItem]) -> usize {
    let mut best = indices[0];
    for index in &indices[1..] {
        if played_at(&episodes[*index]) >= played_at(&episodes[best]) {
            best = *index;
        }
    }
    best
}

/// L'épisode à lancer : celui qu'on a ENTAMÉ (le plus récent), sinon celui
/// qui suit le dernier épisode vu, sinon le premier.
pub fn get_next_episode(episodes: &[MediaItem]) -> NextEpisodeResult {
    let boxed = |index: usize| Box::new(episodes[index].clone());
    if episodes.is_empty() {
        return NextEpisodeResult::Completed { first: None };
    }
    let played = |episode: &MediaItem| episode.user_data.as_ref().and_then(|data| data.played) == Some(true);
    let indices = |keep: &dyn Fn(&MediaItem) -> bool| -> Vec<usize> {
        (0..episodes.len()).filter(|index| keep(&episodes[*index])).collect()
    };
    let started = indices(&|episode| !played(episode) && position_of(episode) > 0);
    if !started.is_empty() {
        let at = most_recent(&started, episodes);
        return NextEpisodeResult::Continue {
            episode: boxed(at),
            position_ticks: position_of(&episodes[at]),
        };
    }
    let finished = indices(&played);
    let Some(last_finished) = finished.last().copied() else {
        return NextEpisodeResult::Start { episode: boxed(0) };
    };
    let anchor = if finished.iter().any(|index| played_at(&episodes[*index]) > 0) {
        most_recent(&finished, episodes)
    } else {
        last_finished
    };
    if anchor + 1 >= episodes.len() {
        NextEpisodeResult::Completed { first: Some(boxed(0)) }
    } else {
        NextEpisodeResult::Next {
            episode: boxed(anchor + 1),
        }
    }
}

/// Ce que « Lire » fait d'une série.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum SeriesPlayTarget {
    #[serde(rename_all = "camelCase")]
    Episode {
        episode_id: String,
    },
    #[serde(rename_all = "camelCase")]
    Rewatch {
        episode_id: String,
    },
    Detail,
}

pub fn series_play_target(result: Option<&NextEpisodeResult>) -> SeriesPlayTarget {
    match result {
        None | Some(NextEpisodeResult::Completed { first: None }) => SeriesPlayTarget::Detail,
        Some(NextEpisodeResult::Completed { first: Some(first) }) => SeriesPlayTarget::Rewatch {
            episode_id: first.id.clone(),
        },
        Some(
            NextEpisodeResult::Start { episode }
            | NextEpisodeResult::Continue { episode, .. }
            | NextEpisodeResult::Next { episode },
        ) => SeriesPlayTarget::Episode {
            episode_id: episode.id.clone(),
        },
    }
}

/// « S01E02 » — le code d'un épisode, numéros sur deux chiffres ; absent : 0.
pub fn format_episode_code_padded(season: Option<i32>, episode: Option<i32>) -> String {
    format!("S{:0>2}E{:0>2}", season.unwrap_or(0), episode.unwrap_or(0))
}

/// « S2 · E5 » — le code d'un épisode, tel quel ; absent : « ? ».
pub fn format_episode_code_dot(season: Option<i32>, episode: Option<i32>) -> String {
    let show = |number: Option<i32>| number.map_or_else(|| "?".to_owned(), |value| value.to_string());
    format!("S{} · E{}", show(season), show(episode))
}

/// Le libellé du bouton de lecture d'une série ; `None` quand tout est vu.
pub fn get_next_episode_label(result: &NextEpisodeResult) -> Option<String> {
    let code = |episode: &MediaItem| format_episode_code_padded(episode.parent_index_number, episode.index_number);
    match result {
        NextEpisodeResult::Completed { .. } => None,
        NextEpisodeResult::Start { episode } => Some(format!("Commencer {}", code(episode))),
        NextEpisodeResult::Continue {
            episode,
            position_ticks,
        } => Some(format!(
            "Continuer {} — {}",
            code(episode),
            format_position(*position_ticks)
        )),
        NextEpisodeResult::Next { episode } => Some(format!("Episode suivant : {}", code(episode))),
    }
}

/// Ce que la pilule de lecture de la FICHE dit d'une série (`DetailPlayButton`) : reprendre ou
/// lire, et l'épisode visé en code pointé (« S2 · E1 ») — sans code pour un premier épisode jamais
/// commencé ni pour une série vue en entier.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SeriesPlayPill {
    pub resume: bool,
    pub code: Option<String>,
}

pub fn series_play_pill(result: &NextEpisodeResult) -> SeriesPlayPill {
    let code = |episode: &MediaItem| {
        Some(format_episode_code_dot(
            episode.parent_index_number,
            episode.index_number,
        ))
    };
    match result {
        NextEpisodeResult::Continue { episode, .. } => SeriesPlayPill {
            resume: true,
            code: code(episode),
        },
        NextEpisodeResult::Next { episode } => SeriesPlayPill {
            resume: false,
            code: code(episode),
        },
        NextEpisodeResult::Start { .. } | NextEpisodeResult::Completed { .. } => SeriesPlayPill::default(),
    }
}
