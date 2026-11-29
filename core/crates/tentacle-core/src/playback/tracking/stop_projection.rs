//! Ce que Jellyfin ÉCRIRA à l'arrêt d'une lecture, calculé de ce côté-ci.
//!
//! Portage à l'identique de `hooks/stopProjection.ts` (api-client).
//!
//! # Pourquoi le calculer nous-mêmes
//!
//! Jellyfin 12.1 accuse l'arrêt (`/Sessions/Playing/Stopped`, 2xx) AVANT
//! d'avoir écrit la reprise. Mesuré depuis la TV sur quatre arrêts : écrite
//! aussitôt (deux fois), après 4 à 12 s (une fois), jamais (une fois — l'état
//! final était celui du rapport de DÉBUT de cette lecture ; une écriture hors
//! d'ordre). Relue aussitôt après l'arrêt, la fiche affichait « Lecture » et
//! relançait à 0:00 un film quitté à 30 min.
//!
//! # La règle
//!
//! Celle de Jellyfin (`UserDataManager.UpdatePlayState`), avec ses réglages
//! par défaut — seul `MaxResumePct` est lu du serveur :
//! - sous `MinResumePct` (5 %) : position 0, l'état « vu » n'est pas touché ;
//! - au-delà de `MaxResumePct` (90 %), ou au bout : « vu », position 0 ;
//! - un titre de moins de `MinResumeDuration` (5 min) : « vu », position 0 ;
//! - sinon la position, et plus « vu » : un titre repris n'est plus terminé.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::items::TrackingUserData;
use super::js_date::js_date_parse;
use crate::playback::js_number::js_round;

/// Jellyfin compte en ticks de 100 ns.
pub(super) const TICKS_PER_SECOND: f64 = 10_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingStopProjection {
    pub position_ticks: f64,
    /// `null` : Jellyfin ne touchera pas à l'état « vu ».
    pub played: Option<bool>,
}

/// Les seuils de reprise de Jellyfin, à leurs valeurs par défaut.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResumeRules {
    pub min_resume_pct: f64,
    pub max_resume_pct: f64,
    pub min_resume_duration_seconds: f64,
}

pub const RESUME_RULES: ResumeRules = ResumeRules {
    min_resume_pct: 5.0,
    max_resume_pct: 90.0,
    min_resume_duration_seconds: 300.0,
};

/// L'arrêt à projeter : où, sur quelle durée, avec quel seuil du serveur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingStopInput {
    pub position_seconds: f64,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub runtime_ticks: Option<f64>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub max_resume_pct: Option<f64>,
}

/// `Math.max(a, b)` : un NaN l'emporte.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `None` : durée inconnue — le serveur tranche seul.
pub fn project_stop(stop: &TrackingStopInput) -> Option<TrackingStopProjection> {
    let runtime = stop.runtime_ticks.unwrap_or(0.0);
    // `!(runtime > 0)` : un NaN n'est pas une durée.
    if runtime.is_nan() || runtime <= 0.0 || !stop.position_seconds.is_finite() {
        return None;
    }
    let position = js_max(0.0, js_round(stop.position_seconds * TICKS_PER_SECOND));
    let percent = (position / runtime) * 100.0;
    let max_percent = stop.max_resume_pct.unwrap_or(RESUME_RULES.max_resume_pct);
    let stays = |position_ticks: f64, played: Option<bool>| Some(TrackingStopProjection { position_ticks, played });
    if position == 0.0 || percent < RESUME_RULES.min_resume_pct {
        return stays(0.0, None);
    }
    if percent > max_percent || position >= runtime {
        return stays(0.0, Some(true));
    }
    if runtime / TICKS_PER_SECOND < RESUME_RULES.min_resume_duration_seconds {
        return stays(0.0, Some(true));
    }
    stays(position, Some(false))
}

/// Le patch local d'une projection : ce que la fiche et les listes montrent.
/// ⚠️ Champs de `UserData` (Jellyfin) : ils ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct TrackingUserDataPatch {
    pub playback_position_ticks: f64,
    pub played_percentage: f64,
    /// Absent : l'état « vu » reste celui qu'il était.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub played: Option<bool>,
}

pub fn projection_patch(projection: &TrackingStopProjection, runtime_ticks: f64) -> TrackingUserDataPatch {
    TrackingUserDataPatch {
        playback_position_ticks: projection.position_ticks,
        played_percentage: if projection.position_ticks > 0.0 {
            (projection.position_ticks / runtime_ticks) * 100.0
        } else {
            0.0
        },
        played: projection.played,
    }
}

/// Le milieu du titre, là où toute configuration raisonnable de Jellyfin garde
/// une reprise : seuls ces arrêts-là sont défendus contre une relecture en
/// retard, et réparés. Près du début ou de la fin, le verdict du serveur (ses
/// propres seuils, peut-être réglés autrement) n'est jamais combattu.
pub fn stop_worth_defending(
    projection: &TrackingStopProjection,
    runtime_ticks: f64,
    max_resume_pct: Option<f64>,
) -> bool {
    if projection.played != Some(false) || runtime_ticks / TICKS_PER_SECOND < 600.0 {
        return false;
    }
    let percent = (projection.position_ticks / runtime_ticks) * 100.0;
    percent >= 10.0 && percent <= max_resume_pct.unwrap_or(RESUME_RULES.max_resume_pct) - 5.0
}

/// Deux positions à moins de 3 s l'une de l'autre disent la même chose.
const AGREE_TICKS: f64 = 3.0 * TICKS_PER_SECOND;
/// Les horloges du téléviseur et du serveur : l'écart toléré, en faveur du serveur.
pub(super) const CLOCK_SKEW_MS: f64 = 2_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum TrackingServerVerdict {
    Agrees,
    Newer,
    Older,
}

/// Notre arrêt : sa projection, et l'instant où il a eu lieu (ms).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackingStopMark {
    pub position_ticks: f64,
    pub played: Option<bool>,
    pub stopped_at: f64,
}

/// Ce que dit une réponse du serveur face à notre arrêt.
/// - `newer` : LA DATE GAGNE — une lecture a commencé après notre arrêt (un
///   autre appareil, ou celui-ci) ; le serveur a raison. `LastPlayedDate` est
///   posée au DÉBUT d'une lecture, jamais à l'arrêt.
/// - `agrees` : il a écrit notre arrêt.
/// - `older` : une réponse d'avant l'écriture (en retard, ou écrasée).
pub fn judge_server_user_data(stop: &TrackingStopMark, data: &TrackingUserData) -> TrackingServerVerdict {
    let last = match data.last_played_date.as_deref() {
        Some(date) if !date.is_empty() => js_date_parse(date),
        _ => f64::NAN,
    };
    if last.is_finite() && last >= stop.stopped_at - CLOCK_SKEW_MS {
        return TrackingServerVerdict::Newer;
    }
    let close_enough = (data.playback_position_ticks.unwrap_or(0.0) - stop.position_ticks).abs() <= AGREE_TICKS;
    let played_matches = match stop.played {
        None => true,
        Some(played) => data.played.unwrap_or(false) == played,
    };
    if close_enough && played_matches {
        TrackingServerVerdict::Agrees
    } else {
        TrackingServerVerdict::Older
    }
}
