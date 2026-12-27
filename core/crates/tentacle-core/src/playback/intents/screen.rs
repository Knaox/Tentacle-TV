//! Sur la porte : les règles que l'ÉCRAN du lecteur lit autour de la lecture — la panne vue d'un
//! fichier local, les cadences de « Vous regardez encore ? », le code d'un épisode, ce qu'un titre
//! a de lisible, ce que l'app tient du système, les bornes de « avant la fin », le recul de mpv.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::library::health::outage::{JellyfinHealth, OutageView};
use crate::playback::device::{ScreenMode, screen_mode};
use crate::playback::engines::seek_landing;
use crate::playback::keep_awake::{self, Hold, Source};
use crate::playback::recovery::{self, PlaybackJellyfinHealthState, PlaybackOrigin};
use crate::playback::segments;
use crate::playback::still_watching::{self, StillWatchingSession};
use crate::playback::tracking::{EpisodeCodeStyle, format_episode_code};
use crate::playback::watch::{WatchKind, watch_kind};

/// La séance du lecteur précédent, et l'heure de sa fermeture.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingLeft {
    pub session: StillWatchingSession,
    pub closed_at: f64,
}

/// Les cadences du lecteur autour de « Vous regardez encore ? » (millisecondes).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StillWatchingCadence {
    /// Le lecteur redonne ses faits au minuteur (`stillWatchingStep`, `tick`) toutes les…
    pub tick_ms: f64,
    /// Hors du lecteur plus longtemps : ce n'est plus un enchaînement.
    pub reentry_reset_ms: f64,
    /// Un mouvement du pointeur ne compte qu'une fois toutes les…
    pub pointer_throttle_ms: f64,
}

/// La saison et le numéro d'un épisode ; absents : inconnus.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpisodeNumbers {
    pub season: Option<f64>,
    pub episode: Option<f64>,
}

/// Ce que l'app tient du système, et quand redemander.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct KeepAwake {
    pub hold: Hold,
    /// La fin d'une grâce, en millisecondes ; `null` : rien à attendre sans nouvel évènement.
    pub recheck_in_ms: Option<u64>,
}

/// Les bornes du réglage « avant la fin » (la fiche de l'épisode suivant).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BeforeEndLimits {
    pub max_rules: usize,
    pub seconds_min: f64,
    pub seconds_max: f64,
    pub percent_min: f64,
    pub percent_max: f64,
}

/// Une option de mpv à poser avant d'ouvrir une source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MpvSeekBackoff {
    pub option: String,
    pub seconds: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlaybackScreenIntent {
    /// Une panne de Jellyfin atteint-elle cette lecture ? Jamais un fichier de l'appareil.
    OutageReaches {
        origin: PlaybackOrigin,
    },
    /// La vue de la panne POUR cette lecture (`library.outageView` : celle de tous).
    OutageViewFor {
        origin: PlaybackOrigin,
        health: JellyfinHealth,
        now: f64,
        #[serde(default)]
        #[ts(optional = nullable)]
        clock_offset_ms: Option<f64>,
    },
    /// L'état de Jellyfin à donner au portillon des erreurs de cette lecture (`outageGate*`).
    OutageGateStateFor {
        origin: PlaybackOrigin,
        state: PlaybackJellyfinHealthState,
    },
    StillWatchingCadence,
    /// La séance d'un lecteur qui s'ouvre : celle d'avant s'il s'est fermé il y a moins d'une minute.
    StillWatchingReentry {
        #[serde(default)]
        #[ts(optional = nullable)]
        previous: Option<StillWatchingLeft>,
        now: f64,
    },
    /// Ce mouvement du pointeur compte-t-il comme une présence ?
    StillWatchingMoveCounts {
        #[serde(default)]
        #[ts(optional = nullable)]
        last_counted: Option<f64>,
        now: f64,
    },
    /// Les codes d'une liste d'épisodes : « S2 · E5 », ou « S02E05 » (`padded`).
    EpisodeCodes {
        items: Vec<EpisodeNumbers>,
        #[serde(default)]
        style: EpisodeCodeStyle,
    },
    /// Ce qu'un titre est pour le lecteur (`item` : tel que Jellyfin le rend).
    WatchKind {
        #[ts(type = "unknown")]
        item: Value,
    },
    /// Ce que l'app doit tenir du système, d'après ce qui joue.
    KeepAwake {
        sources: Vec<Source>,
    },
    BeforeEndLimits,
    /// Le mode que l'écran d'un téléphone Android doit prendre pour ce film ; `null` : laisser faire le téléphone.
    ScreenMode {
        modes: Vec<ScreenMode>,
        #[serde(default)]
        #[ts(optional = nullable)]
        current: Option<f64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        frame_rate: Option<f64>,
    },
    /// Le recul du démultiplexeur de mpv, à poser à CHAQUE ouverture (12 s sur un HLS, sinon 0).
    MpvSeekBackoff {
        is_hls: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum PlaybackScreenAnswer {
    OutageReaches(bool),
    OutageViewFor(OutageView),
    OutageGateStateFor(PlaybackJellyfinHealthState),
    StillWatchingCadence(StillWatchingCadence),
    StillWatchingReentry(StillWatchingSession),
    StillWatchingMoveCounts(bool),
    EpisodeCodes(Vec<String>),
    WatchKind(WatchKind),
    KeepAwake(KeepAwake),
    BeforeEndLimits(BeforeEndLimits),
    ScreenMode(Option<ScreenMode>),
    MpvSeekBackoff(MpvSeekBackoff),
}

pub fn handle(intent: PlaybackScreenIntent) -> PlaybackScreenAnswer {
    use PlaybackScreenAnswer as A;
    use PlaybackScreenIntent as I;
    match intent {
        I::OutageReaches { origin } => A::OutageReaches(recovery::outage_reaches(origin)),
        I::OutageViewFor {
            origin,
            health,
            now,
            clock_offset_ms,
        } => A::OutageViewFor(recovery::outage_view_for(origin, &health, now, clock_offset_ms)),
        I::OutageGateStateFor { origin, state } => {
            A::OutageGateStateFor(recovery::outage_gate_state_for(origin, state))
        }
        I::StillWatchingCadence => A::StillWatchingCadence(StillWatchingCadence {
            tick_ms: still_watching::STILL_WATCHING_TICK_MS,
            reentry_reset_ms: still_watching::STILL_WATCHING_REENTRY_RESET_MS,
            pointer_throttle_ms: still_watching::STILL_WATCHING_POINTER_THROTTLE_MS,
        }),
        I::StillWatchingReentry { previous, now } => {
            let previous = previous.map(|left| (left.session, left.closed_at));
            A::StillWatchingReentry(still_watching::still_watching_reentry(previous, now))
        }
        I::StillWatchingMoveCounts { last_counted, now } => {
            A::StillWatchingMoveCounts(still_watching::still_watching_move_counts(last_counted, now))
        }
        I::EpisodeCodes { items, style } => A::EpisodeCodes(
            items
                .iter()
                .map(|numbers| format_episode_code(numbers.season, numbers.episode, style))
                .collect(),
        ),
        I::WatchKind { item } => A::WatchKind(watch_kind(&item)),
        I::KeepAwake { sources } => A::KeepAwake(KeepAwake {
            hold: keep_awake::decide(&sources),
            recheck_in_ms: keep_awake::recheck_in_ms(&sources),
        }),
        I::BeforeEndLimits => A::BeforeEndLimits(BeforeEndLimits {
            max_rules: segments::BEFORE_END_MAX_RULES,
            seconds_min: segments::NEXT_BEFORE_END_SECONDS_MIN,
            seconds_max: segments::NEXT_BEFORE_END_SECONDS_MAX,
            percent_min: segments::NEXT_BEFORE_END_PERCENT_MIN,
            percent_max: segments::NEXT_BEFORE_END_PERCENT_MAX,
        }),
        I::ScreenMode {
            modes,
            current,
            frame_rate,
        } => A::ScreenMode(screen_mode(&modes, current, frame_rate)),
        I::MpvSeekBackoff { is_hls } => A::MpvSeekBackoff(MpvSeekBackoff {
            option: seek_landing::BACKOFF_OPTION.to_owned(),
            seconds: seek_landing::initial_backoff_s(is_hls),
        }),
    }
}
