//! L'ÉTAT DE VISIONNAGE : vu, en cours, l'avancement — et l'épisode suivant
//! d'une série, le successeur de celui qu'on vient de REGARDER, jamais le
//! premier trou.
//!
//! Portage à l'identique de `watchState.ts` (shared). L'ancien algorithme
//! cherchait le premier épisode non terminé : commencer une saison par son
//! épisode 6 et le finir renvoyait « suivant : épisode 1 ». L'ancre est la
//! dernière LECTURE, qui est ce que l'utilisateur a en tête.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::episode_code::{EpisodeCodeStyle, format_episode_code, pad_start_2};
use super::items::{TrackingItem, TrackingUserData};
use super::js_date::js_date_parse;
use super::stop_projection::TICKS_PER_SECOND;
use crate::playback::js_number::{js_number_string, js_round};

/// L'état de visionnage d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TrackingWatchStatus {
    Unwatched,
    InProgress,
    Watched,
}

pub fn get_watch_status(user_data: Option<&TrackingUserData>) -> TrackingWatchStatus {
    let Some(data) = user_data else {
        return TrackingWatchStatus::Unwatched;
    };
    if data.played.unwrap_or(false) {
        return TrackingWatchStatus::Watched;
    }
    if data.playback_position_ticks.is_some_and(|position| position > 0.0) {
        TrackingWatchStatus::InProgress
    } else {
        TrackingWatchStatus::Unwatched
    }
}

/// L'avancement de la lecture, de 0 à 100.
pub fn get_progress_percent(item: &TrackingItem) -> f64 {
    let position = item.position_ticks();
    let duration = item.run_time_ticks.unwrap_or(0.0);
    if duration <= 0.0 || position <= 0.0 {
        return 0.0;
    }
    let percent = js_round((position / duration) * 100.0);
    // `Math.min(100, …)` : un NaN l'emporte.
    if percent.is_nan() { f64::NAN } else { percent.min(100.0) }
}

/// Des ticks en « h:mm:ss », ou « m:ss » sous l'heure.
pub fn format_position(ticks: f64) -> String {
    let total_seconds = (ticks / TICKS_PER_SECOND).floor();
    let hours = (total_seconds / 3600.0).floor();
    let minutes = ((total_seconds % 3600.0) / 60.0).floor();
    let seconds = total_seconds % 60.0;
    if hours > 0.0 {
        format!(
            "{}:{}:{}",
            js_number_string(hours),
            pad_start_2(minutes),
            pad_start_2(seconds)
        )
    } else {
        format!("{}:{}", js_number_string(minutes), pad_start_2(seconds))
    }
}

/// Ce que rend l'algorithme de l'épisode suivant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum TrackingNextEpisodeResult {
    /// Tout est vu ; `first` : le premier épisode, pour « Revoir depuis le début ».
    #[serde(rename = "completed")]
    Completed {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        first: Option<TrackingItem>,
    },
    #[serde(rename = "start")]
    Start { episode: TrackingItem },
    #[serde(rename = "continue", rename_all = "camelCase")]
    Continue { episode: TrackingItem, position_ticks: f64 },
    #[serde(rename = "next")]
    Next { episode: TrackingItem },
}

/// `LastPlayedDate` en millisecondes ; 0 sans date, ou illisible.
fn played_at(episode: &TrackingItem) -> f64 {
    let raw = episode
        .user_data
        .as_ref()
        .and_then(|data| data.last_played_date.as_deref())
        .filter(|raw| !raw.is_empty());
    let Some(raw) = raw else {
        return 0.0;
    };
    let time = js_date_parse(raw);
    if time.is_nan() { 0.0 } else { time }
}

/// Le plus récent d'une liste non vide, l'ordre de la série départageant les
/// ex æquo — deux épisodes sans date, ou marqués vus d'un même geste, rendent
/// un verdict stable (le DERNIER dans l'ordre).
fn most_recent(episodes: &[TrackingItem], indices: &[usize]) -> Option<usize> {
    let (first, rest) = indices.split_first()?;
    Some(rest.iter().fold(*first, |best, index| {
        if played_at(&episodes[*index]) >= played_at(&episodes[best]) {
            *index
        } else {
            best
        }
    }))
}

/// L'épisode suivant d'une série.
///
/// La liste DOIT être triée par saison puis épisode : le successeur est pris
/// à l'index, il traverse donc les saisons. Les règles, dans l'ordre :
/// 1. un épisode EN COURS (position > 0, non terminé) → le reprendre ; le
///    plus récent gagne si plusieurs le sont ;
/// 2. sinon, l'épisode joué le plus récemment → son successeur ; pas de
///    successeur → série terminée ;
/// 3. rien n'a jamais été joué → commencer par le premier ;
/// 4. des lectures mais aucune date → le DERNIER terminé dans l'ordre.
pub fn get_next_episode(episodes: &[TrackingItem]) -> TrackingNextEpisodeResult {
    let Some(first) = episodes.first() else {
        return TrackingNextEpisodeResult::Completed { first: None };
    };
    let indices_where = |keep: &dyn Fn(&TrackingItem) -> bool| -> Vec<usize> {
        (0..episodes.len()).filter(|index| keep(&episodes[*index])).collect()
    };

    // 1. Une lecture entamée l'emporte : c'est là qu'on s'est arrêté.
    let started = indices_where(&|episode| !episode.is_played() && episode.position_ticks() > 0.0);
    if let Some(index) = most_recent(episodes, &started) {
        return TrackingNextEpisodeResult::Continue {
            episode: episodes[index].clone(),
            position_ticks: episodes[index].position_ticks(),
        };
    }

    // 2. Le dernier épisode terminé — par date, ou à défaut par l'ordre.
    let finished = indices_where(&TrackingItem::is_played);
    let Some(last_finished) = finished.last().copied() else {
        return TrackingNextEpisodeResult::Start { episode: first.clone() };
    };
    let dated = finished.iter().any(|index| played_at(&episodes[*index]) > 0.0);
    let anchor = if dated {
        most_recent(episodes, &finished).unwrap_or(last_finished)
    } else {
        last_finished
    };

    match episodes.get(anchor + 1) {
        Some(next) => TrackingNextEpisodeResult::Next { episode: next.clone() },
        None => TrackingNextEpisodeResult::Completed {
            first: Some(first.clone()),
        },
    }
}

/// Ce que « Lecture » lance pour une SÉRIE — jamais la série elle-même, que
/// le lecteur ne sait pas lire (PlaybackInfo d'un identifiant de série : 500
/// de Jellyfin) : l'épisode à reprendre ou à suivre ; une série entièrement
/// vue se REVOIT depuis son premier épisode ; sans épisode connu, la fiche.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind")]
#[ts(export)]
pub enum TrackingSeriesPlayTarget {
    #[serde(rename = "episode", rename_all = "camelCase")]
    Episode { episode_id: String },
    #[serde(rename = "rewatch", rename_all = "camelCase")]
    Rewatch { episode_id: String },
    #[serde(rename = "detail")]
    Detail,
}

pub fn series_play_target(result: Option<&TrackingNextEpisodeResult>) -> TrackingSeriesPlayTarget {
    match result {
        None | Some(TrackingNextEpisodeResult::Completed { first: None }) => TrackingSeriesPlayTarget::Detail,
        Some(TrackingNextEpisodeResult::Completed { first: Some(first) }) => TrackingSeriesPlayTarget::Rewatch {
            episode_id: first.id.clone(),
        },
        Some(
            TrackingNextEpisodeResult::Start { episode }
            | TrackingNextEpisodeResult::Continue { episode, .. }
            | TrackingNextEpisodeResult::Next { episode },
        ) => TrackingSeriesPlayTarget::Episode {
            episode_id: episode.id.clone(),
        },
    }
}

/// Le texte de l'épisode suivant (en français, tel que le TypeScript l'écrit).
pub fn get_next_episode_label(result: &TrackingNextEpisodeResult) -> Option<String> {
    let code = |episode: &TrackingItem| {
        format_episode_code(
            episode.parent_index_number,
            episode.index_number,
            EpisodeCodeStyle::Padded,
        )
    };
    match result {
        TrackingNextEpisodeResult::Completed { .. } => None,
        TrackingNextEpisodeResult::Start { episode } => Some(format!("Commencer {}", code(episode))),
        TrackingNextEpisodeResult::Continue {
            episode,
            position_ticks,
        } => Some(format!(
            "Continuer {} — {}",
            code(episode),
            format_position(*position_ticks)
        )),
        TrackingNextEpisodeResult::Next { episode } => Some(format!("Episode suivant : {}", code(episode))),
    }
}
