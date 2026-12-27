//! Deux faits de la fiche d'un titre : la REPRISE (où en est la lecture, et
//! combien il en reste) et la FIN (l'heure à laquelle le titre se terminerait
//! s'il était lancé maintenant).
//!
//! Portage à l'identique de `resumeState` (`utils/detailStage.ts`, shared) et
//! de `playbackEndsAt` (`utils/mediaFacts.ts`, shared).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::items::TrackingItem;
use super::js_date::js_time_clip;
use super::stop_projection::TICKS_PER_SECOND;
use crate::playback::js_number::js_truthy;

const TICKS_PER_MINUTE: f64 = 60.0 * 10_000_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResumeState {
    /// Avancement, de 0 à 1.
    pub progress: f64,
    /// Minutes restantes (`minutes_to_go`), `null` sans durée connue.
    pub remaining_minutes: Option<f64>,
}

/// LE TEMPS QU'IL RESTE, en minutes : la plus proche, jamais sous une ; `None` : fini, ou une durée inconnue. La seule règle :
/// l'accueil, la fiche, la feuille, les listes, les épisodes et le hors ligne la prennent ici, deux écrans ne se contredisent pas.
pub fn minutes_to_go(runtime: f64, position: f64) -> Option<f64> {
    let left = runtime - position;
    (runtime > 0.0 && left > 0.0).then(|| (left / TICKS_PER_MINUTE + 0.5).floor().max(1.0))
}

/// Ce qu'il reste d'une lecture entamée, ou `None` s'il n'y a rien à reprendre.
///
/// Le seuil haut est à 99 % et non 100 : Jellyfin rend couramment 99,4 % sur
/// un titre vu jusqu'au générique, et la fiche affichait « Reprendre » à côté
/// d'un « vu ». Une série n'a pas de reprise propre : c'est son épisode qui
/// en a une.
pub fn resume_state(item: &TrackingItem) -> Option<ResumeState> {
    if item.is_kind("Series") || item.is_kind("BoxSet") || item.is_kind("Season") {
        return None;
    }
    let position = item.position_ticks();
    let runtime = item.run_time_ticks.unwrap_or(0.0);
    let percent = if runtime > 0.0 {
        (position / runtime) * 100.0
    } else {
        item.user_data
            .as_ref()
            .and_then(|data| data.played_percentage)
            .unwrap_or(0.0)
    };
    // `!(percent > 0 && percent < 99)` : un NaN n'est pas une reprise.
    if !(percent > 0.0 && percent < 99.0) || position <= 0.0 {
        return None;
    }
    Some(ResumeState {
        progress: percent / 100.0,
        remaining_minutes: minutes_to_go(runtime, position),
    })
}

/// L'instant de fin (ms depuis 1970) si l'on lançait maintenant ; `None` sans
/// durée ou s'il reste moins d'une minute. Le TypeScript rend une `Date` :
/// c'est sa valeur de temps (`getTime()`), NaN pour une date hors bornes.
pub fn playback_ends_at(item: &TrackingItem, now_ms: f64) -> Option<f64> {
    if item.is_kind("Series") || item.is_kind("BoxSet") {
        return None;
    }
    // `!item.RunTimeTicks` : absent, 0 ou NaN.
    let runtime = item.run_time_ticks.filter(|runtime| js_truthy(*runtime))?;
    let remaining = (runtime - item.position_ticks()) / TICKS_PER_SECOND;
    // `!(remaining > 60)` : un NaN ne passe pas.
    if remaining.is_nan() || remaining <= 60.0 {
        return None;
    }
    Some(js_time_clip(now_ms + remaining * 1000.0))
}
