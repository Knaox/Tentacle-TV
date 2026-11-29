//! L'état de visionnage d'une SÉRIE à la relance à froid, quand Jellyfin n'a
//! pas écrit l'arrêt du marqueur (12.1 l'accuse parfois sans l'écrire).
//!
//! Portage à l'identique de `playback/coldStartResume.ts` (tv-core). La fiche
//! de la série tire « Reprendre S1 · E5 », sa jauge et sa saison de l'état de
//! visionnage, que le serveur calcule sur ses propres reprises — périmées
//! dans ce cas. La position du marqueur, adoptée sur l'épisode (la date
//! gagne), doit y arriver aussi.
//!
//! Même règle que l'épisode suivant : un épisode ENTAMÉ l'emporte, le plus
//! récent s'il y en a plusieurs. Notre arrêt est le plus récent — sauf si le
//! serveur montre un autre épisode entamé APRÈS lui (un autre appareil) : la
//! date gagne, le serveur a raison.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::items::TrackingItem;
use super::js_date::js_date_parse;
use super::stop_projection::CLOCK_SKEW_MS;
use super::watch_state::TrackingNextEpisodeResult;

/// L'épisode tel que l'adoption l'a patché, et sa reprise. Une REPRISE
/// seulement (position > 0, pas « vu ») : un arrêt au tout début ou à la fin
/// laisse le verdict au serveur, qui en déduit seul l'épisode suivant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColdStartSeriesStop {
    pub episode: TrackingItem,
    pub position_ticks: f64,
    pub stopped_at: f64,
}

pub fn series_resume_after_stop(
    server: &TrackingNextEpisodeResult,
    stop: &ColdStartSeriesStop,
) -> TrackingNextEpisodeResult {
    if let TrackingNextEpisodeResult::Continue { episode, .. } = server
        && episode.id != stop.episode.id
    {
        let last_played = episode
            .user_data
            .as_ref()
            .and_then(|data| data.last_played_date.as_deref())
            .unwrap_or("");
        let started_at = js_date_parse(last_played);
        if started_at.is_finite() && started_at >= stop.stopped_at - CLOCK_SKEW_MS {
            return server.clone();
        }
    }
    TrackingNextEpisodeResult::Continue {
        episode: stop.episode.clone(),
        position_ticks: stop.position_ticks,
    }
}
