//! Le SAUT pendant un transcodage — une seule règle pour le mobile, l'iPad, le
//! web et le bureau, comme sur l'Apple TV.
//!
//! Portage à l'identique de `player/transcodeSeek.ts` (shared). Sauter loin
//! dans un flux converti demande à Jellyfin un segment qu'il n'a pas encore
//! produit : il arrête son ffmpeg et le relance à ce point. Deux règles :
//!
//! 1. **Des sauts rapides = UN seul redémarrage.** Chaque saut part de la
//!    cible du précédent, et le lecteur n'est déplacé qu'une fois les appuis
//!    calmés (`SEEK_SETTLE_MS`) : cinq « +30 s » font un saut de 2 min 30, et
//!    un seul ffmpeg relancé au lieu de cinq.
//! 2. **Le chargement se voit.** L'indicateur tout de suite, une phrase après
//!    `SEEK_SLOW_HINT_MS`, le modèle d'erreur au délai dépassé
//!    (`SEEK_TIMEOUT_MS`, cause `seekTimeout`).
//!
//! Hors transcodage (lecture directe, fichier local), le saut part tout de
//! suite : le lecteur y lit des octets déjà disponibles.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::{js_max, js_min};

/// Le calme après le dernier appui avant de déplacer le lecteur.
pub const SEEK_SETTLE_MS: f64 = 600.0;

/// La phrase sous l'indicateur — à l'Apple TV, le même délai de patience.
pub const SEEK_SLOW_HINT_MS: f64 = 5_000.0;

/// Au-delà, la main à l'utilisateur. Un serveur peu puissant met parfois
/// plusieurs dizaines de secondes à relancer une conversion lourde : une
/// minute sans image, c'est une panne.
pub const SEEK_TIMEOUT_MS: f64 = 60_000.0;

/// Une demande de saut : vers une position du film (`to`), ou d'un écart
/// depuis la cible en cours (`by`). `to` l'emporte s'il est là.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum TranscodeSeekRequest {
    To { to: f64 },
    By { by: f64 },
}

/// Les sauts en attente d'être appliqués au lecteur.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TranscodePendingSeek {
    /// La position visée, en secondes du film, déjà bornée.
    pub target: f64,
    /// Le dernier appui (horloge de l'appelant).
    pub last_at: f64,
}

/// Un appui de plus : la cible cumulée. `base` est la position de départ du
/// PREMIER appui — ensuite, chaque écart part de la cible précédente. Bornée
/// à `[0, durée]` (durée inconnue : 0, rien en haut).
pub fn accumulate_seek(
    pending: Option<&TranscodePendingSeek>,
    request: TranscodeSeekRequest,
    base: f64,
    now: f64,
    duration: f64,
) -> TranscodePendingSeek {
    let from = pending.map_or(base, |pending| pending.target);
    let raw = match request {
        TranscodeSeekRequest::To { to } => to,
        TranscodeSeekRequest::By { by } => from + by,
    };
    let upper = if duration > 0.0 { duration } else { f64::INFINITY };
    TranscodePendingSeek {
        target: js_max(0.0, js_min(raw, upper)),
        last_at: now,
    }
}

/// Quand appliquer les sauts en attente : après le calme.
pub fn seek_due_at(pending: &TranscodePendingSeek) -> f64 {
    pending.last_at + SEEK_SETTLE_MS
}

/// Où en est l'attente d'un saut, depuis le PREMIER appui :
/// `loading` (l'indicateur, tout de suite), `slow` (l'indicateur et sa
/// phrase), `failed` (le délai est dépassé — le modèle d'erreur).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum TranscodeSeekWaitPhase {
    Idle,
    Loading,
    Slow,
    Failed,
}

pub fn seek_wait_phase(since: Option<f64>, now: f64) -> TranscodeSeekWaitPhase {
    let Some(since) = since else {
        return TranscodeSeekWaitPhase::Idle;
    };
    let elapsed = now - since;
    if elapsed >= SEEK_TIMEOUT_MS {
        TranscodeSeekWaitPhase::Failed
    } else if elapsed >= SEEK_SLOW_HINT_MS {
        TranscodeSeekWaitPhase::Slow
    } else {
        TranscodeSeekWaitPhase::Loading
    }
}

/// Le prochain changement de phase (pour armer UN minuteur), `None` s'il n'y en a plus.
pub fn next_seek_wait_change(since: Option<f64>, now: f64) -> Option<f64> {
    let since = since?;
    [since + SEEK_SLOW_HINT_MS, since + SEEK_TIMEOUT_MS]
        .into_iter()
        .find(|at| *at > now)
}

/// En deçà, une position lue est « au passage visé » — un segment de Jellyfin fait 3 à 6 s.
pub const SEEK_LANDING_TOLERANCE_S: f64 = 3.0;

/// Ce que le lecteur dit de lui au moment où l'on demande si le saut a abouti.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TranscodeSeekSample {
    pub target: f64,
    pub position: f64,
    pub advancing: bool,
    pub buffering: bool,
}

/// Le saut a-t-il abouti ? De la vidéo sort de nouveau (le lecteur ne charge
/// plus et la position avance), au voisinage de la cible. Le voisinage compte :
/// un lecteur rejoue parfois une seconde d'une position ANCIENNE avant de se
/// figer, ce qui ressemblerait sinon à un atterrissage.
pub fn seek_landed(sample: &TranscodeSeekSample) -> bool {
    if sample.buffering || !sample.advancing {
        return false;
    }
    // Un peu avant (segment entamé plus tôt) ou plus loin (la lecture a repris
    // et avance depuis) : jamais une position restée loin derrière.
    let offset = sample.position - sample.target;
    (-SEEK_LANDING_TOLERANCE_S..=SEEK_LANDING_TOLERANCE_S * 4.0).contains(&offset)
}
