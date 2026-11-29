//! L'ARITHMÉTIQUE de la reprise planifiée et des intents en vol — pendant de
//! `watchTogether/groupSchedule.ts` (shared), lu par le moteur et la boucle
//! de dérive. Règles pures : l'heure est toujours donnée.

use serde::{Deserialize, Serialize};

use super::constants::{
    WT_LATE_START_SEEK_S, WT_PENDING_INTENT_MIN_MS, WT_PLAY_LATENCY_MAX_MS, WT_PRESEEK_TOLERANCE_S,
    WT_SEEK_LATENCY_MAX_S, WT_SEEK_LATENCY_MIN_S,
};
use super::js_num::{js_max, js_min, js_round};
use super::position::PlaybackAnchor;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PendingIntentKind {
    Play,
    Pause,
    Seek,
}

/// Un intent envoyé au serveur dont l'écho n'est pas encore revenu.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct PendingIntent {
    pub kind: PendingIntentKind,
    /// Heure locale au-delà de laquelle on cesse de l'attendre (écho perdu).
    pub until: f64,
}

/// Une reprise planifiée est en attente : la salle joue, mais pas encore.
pub fn is_future_anchor(anchor: &PlaybackAnchor, server_now: f64) -> bool {
    !anchor.paused && anchor.state_at_server_time > server_now
}

/// Délai local avant de lancer la lecture : l'instant de reprise, moins la
/// latence de démarrage mesurée de CE lecteur.
pub fn compute_play_delay_ms(anchor_server_time: f64, server_now: f64, play_latency_ms: Option<f64>) -> f64 {
    js_max(0.0, anchor_server_time - server_now - play_latency_ms.unwrap_or(0.0))
}

/// Jusqu'à quand un intent reste en vol : au moins le plancher, ou deux allers-retours.
pub fn pending_intent_until(now: f64, rtt_ms: Option<f64>) -> f64 {
    now + js_max(WT_PENDING_INTENT_MIN_MS, 2.0 * rtt_ms.unwrap_or(0.0))
}

/// Latence de démarrage lissée (moyenne mobile exponentielle, 0,3), bornée.
pub fn update_play_latency(previous: Option<f64>, measured_ms: f64) -> f64 {
    let clamped = js_min(WT_PLAY_LATENCY_MAX_MS, js_max(0.0, measured_ms));
    match previous {
        None => js_round(clamped),
        Some(previous) => js_round(previous * 0.7 + clamped * 0.3),
    }
}

/// Se pré-caler avant une reprise planifiée ? En dessous de la tolérance, un
/// seek coûterait plus qu'il ne corrige.
pub fn needs_preseek(position_s: f64, target_s: f64, tolerance_s: Option<f64>) -> bool {
    (position_s - target_s).abs() > tolerance_s.unwrap_or(WT_PRESEEK_TOLERANCE_S)
}

/// Latence de seek lissée, bornée — l'avance d'un seek dur en lecture.
pub fn update_seek_latency(previous: Option<f64>, measured_s: f64) -> f64 {
    let clamped = js_min(WT_SEEK_LATENCY_MAX_S, js_max(WT_SEEK_LATENCY_MIN_S, measured_s));
    match previous {
        None => clamped,
        Some(previous) => previous * 0.7 + clamped * 0.3,
    }
}

/// Juste après une reprise planifiée, l'écart à la salle (secondes, > 0 = en
/// retard) se corrige-t-il d'UN seek ? Dans les deux sens.
pub fn needs_start_correction(behind_s: f64) -> bool {
    behind_s.abs() > WT_LATE_START_SEEK_S
}

/// Un seek dur de la boucle de dérive, suivi jusqu'à la REPRISE de la lecture.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardSeekWatch {
    /// Instant du seek (ms).
    pub at: f64,
    /// Cible visée (secondes film).
    pub target_s: f64,
    /// Position lue au battement précédent, rien au premier.
    pub last_pos_s: Option<f64>,
}

/// Posé : à moins de ça de la cible, ou au-delà (secondes).
pub const HARD_SEEK_LANDED_S: f64 = 0.5;
/// Au-delà, on cesse d'attendre la reprise : un nouveau seek redevient possible.
pub const HARD_SEEK_WAIT_MAX_MS: f64 = 5_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum HardSeekProgress {
    /// La lecture AVANCE de nouveau près de la cible.
    #[serde(rename_all = "camelCase")]
    Resumed { latency_s: f64 },
    /// Pas encore repartie : aucun nouveau seek dur.
    Waiting,
    /// Trop long : on cesse d'attendre.
    Expired,
}

/// Où en est un seek dur (`hardSeekProgress`).
pub fn hard_seek_progress(watch: &HardSeekWatch, pos_s: f64, now: f64) -> HardSeekProgress {
    let advancing = watch.last_pos_s.is_some_and(|last| pos_s - last > 0.02);
    if advancing && pos_s >= watch.target_s - HARD_SEEK_LANDED_S {
        return HardSeekProgress::Resumed {
            latency_s: (now - watch.at) / 1000.0,
        };
    }
    if now - watch.at > HARD_SEEK_WAIT_MAX_MS {
        HardSeekProgress::Expired
    } else {
        HardSeekProgress::Waiting
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(tag = "rule", rename_all = "camelCase")]
    enum Input {
        #[serde(rename_all = "camelCase")]
        IsFutureAnchor { anchor: PlaybackAnchor, server_now: f64 },
        #[serde(rename_all = "camelCase")]
        PlayDelay {
            anchor_server_time: f64,
            server_now: f64,
            play_latency_ms: Option<f64>,
        },
        #[serde(rename_all = "camelCase")]
        PendingUntil { now: f64, rtt_ms: Option<f64> },
        #[serde(rename_all = "camelCase")]
        PlayLatency { previous: Option<f64>, measured_ms: f64 },
        #[serde(rename_all = "camelCase")]
        NeedsPreseek {
            position_s: f64,
            target_s: f64,
            tolerance_s: Option<f64>,
        },
        #[serde(rename_all = "camelCase")]
        SeekLatency { previous: Option<f64>, measured_s: f64 },
        #[serde(rename_all = "camelCase")]
        StartCorrection { behind_s: f64 },
        #[serde(rename_all = "camelCase")]
        HardSeek { watch: HardSeekWatch, pos_s: f64, now: f64 },
    }

    fn run(input: Input) -> Value {
        match input {
            Input::IsFutureAnchor { anchor, server_now } => is_future_anchor(&anchor, server_now).into(),
            Input::PlayDelay {
                anchor_server_time,
                server_now,
                play_latency_ms,
            } => compute_play_delay_ms(anchor_server_time, server_now, play_latency_ms).into(),
            Input::PendingUntil { now, rtt_ms } => pending_intent_until(now, rtt_ms).into(),
            Input::PlayLatency { previous, measured_ms } => update_play_latency(previous, measured_ms).into(),
            Input::NeedsPreseek {
                position_s,
                target_s,
                tolerance_s,
            } => needs_preseek(position_s, target_s, tolerance_s).into(),
            Input::SeekLatency { previous, measured_s } => update_seek_latency(previous, measured_s).into(),
            Input::StartCorrection { behind_s } => needs_start_correction(behind_s).into(),
            Input::HardSeek { watch, pos_s, now } => {
                serde_json::to_value(hard_seek_progress(&watch, pos_s, now)).unwrap()
            }
        }
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("watch_together/schedule.cases.json");
        assert!(cases.len() >= 40, "le jeu de cas communs est trop mince");
        for case in cases {
            let got = run(case.input);
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}
