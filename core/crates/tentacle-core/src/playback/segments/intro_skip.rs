//! Faut-il montrer la pilule « Passer l'intro », et compter avant de sauter ?
//!
//! Portage à l'identique de `player/introSkip.ts` (shared) : un réducteur
//! sans horloge, que son banc déroule seconde par seconde. Les deux défauts
//! qu'il corrige :
//! 1. **le refus ne se laissait pas défaire** : il vaut pour LE PASSAGE en
//!    cours, pas pour l'épisode — revenir dans l'intro redonne sa chance au
//!    saut automatique ;
//! 2. **la pilule survivait au saut** : la position met du temps à rattraper
//!    (1 Hz, et un saut HLS peut demander plusieurs secondes). L'état
//!    `skipped` masque la pilule pendant ce trajet.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::js_max;

/// Trois secondes : le temps de voir la pilule et de s'y opposer. C'est le
/// DÉFAUT — le délai réel vient du réglage (`autoDelayMs`), passé à chaque
/// entrée de cadre.
pub const SKIP_DELAY_DEFAULT_MS: f64 = 3_000.0;

/// Façade en secondes — la glissière CSS des boutons lit encore ce nom.
pub const INTRO_SKIP_START_SECONDS: f64 = SKIP_DELAY_DEFAULT_MS / 1000.0;

/// Au-delà, on rend le bouton manuel. Un saut peut échouer — réseau coupé,
/// session de transcodage à refaire — et l'utilisateur ne doit pas rester
/// devant une intro sans aucun moyen de la passer.
pub const SKIP_GUARD_MS: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "name", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum IntroSkipState {
    Idle,
    Countdown { remaining_ms: f64 },
    Dismissed,
    Skipped { since_ms: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum IntroSkipInput {
    Frame {
        visible: bool,
        active: bool,
        /// Temps écoulé depuis le cadre précédent — 1000 ms sur web/TV, 250 ms
        /// sur mobile : le décompte est en ms pour absorber les deux cadences.
        elapsed_ms: f64,
        /// Délai avant le saut automatique. Défaut : `SKIP_DELAY_DEFAULT_MS`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional = nullable)]
        delay_ms: Option<f64>,
    },
    Dismiss,
    SkipNow,
}

/// Ce que l'appelant doit faire, en plus de retenir le nouvel état.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IntroSkipAction {
    None,
    Skip,
}

pub const INTRO_SKIP_IDLE: IntroSkipState = IntroSkipState::Idle;

/// Le décompte LOCAL peut-il courir ici ? Jamais en séance Watch Together :
/// c'est le serveur qui arme le décompte pour la salle — le même pour tous —
/// et le lecteur ne fait que l'afficher. Deux décomptes qui courent ne
/// peuvent que se doubler. Hors séance, la question ne se pose pas.
pub fn countdown_allowed(group_session: Option<bool>) -> bool {
    group_session != Some(true)
}

/// `visible` est la fenêtre d'intro telle que le lecteur la calcule déjà. Son
/// front MONTANT réarme : c'est là, et nulle part ailleurs, que le refus tombe.
pub fn decide_intro_skip(
    state: IntroSkipState,
    input: IntroSkipInput,
    previous_visible: bool,
) -> (IntroSkipState, IntroSkipAction) {
    let (visible, active, elapsed_ms, delay_ms) = match input {
        IntroSkipInput::Dismiss => return (IntroSkipState::Dismissed, IntroSkipAction::None),
        IntroSkipInput::SkipNow => return (IntroSkipState::Skipped { since_ms: 0.0 }, IntroSkipAction::Skip),
        IntroSkipInput::Frame {
            visible,
            active,
            elapsed_ms,
            delay_ms,
        } => (visible, active, elapsed_ms, delay_ms),
    };

    // Sortie de l'intro : tout retombe, y compris un saut en vol — la position
    // a rattrapé, c'est précisément ce que le saut attendait.
    if !visible {
        return (INTRO_SKIP_IDLE, IntroSkipAction::None);
    }

    let countdown = IntroSkipState::Countdown {
        remaining_ms: delay_ms.unwrap_or(SKIP_DELAY_DEFAULT_MS),
    };

    // Entrée dans l'intro. Le refus d'un passage précédent ne la suit pas.
    if !previous_visible {
        return (if active { countdown } else { INTRO_SKIP_IDLE }, IntroSkipAction::None);
    }

    let remaining_ms = match state {
        IntroSkipState::Skipped { since_ms } => {
            let since_ms = since_ms + elapsed_ms;
            // Le saut n'a jamais abouti : on rend le bouton manuel plutôt que de
            // laisser l'utilisateur devant une intro qu'il ne peut plus passer.
            let next = if since_ms >= SKIP_GUARD_MS {
                INTRO_SKIP_IDLE
            } else {
                IntroSkipState::Skipped { since_ms }
            };
            return (next, IntroSkipAction::None);
        }
        IntroSkipState::Dismissed => return (state, IntroSkipAction::None),
        // La préférence peut s'éteindre pendant le décompte : il s'arrête, la
        // pilule reste, et elle redevient ce qu'elle était — un bouton.
        _ if !active => return (INTRO_SKIP_IDLE, IntroSkipAction::None),
        IntroSkipState::Idle => return (countdown, IntroSkipAction::None),
        IntroSkipState::Countdown { remaining_ms } => remaining_ms,
    };

    // `elapsedMs` nul = simple réévaluation (la préférence vient de changer),
    // pas un battement d'horloge : le décompte ne doit pas y perdre de temps.
    if elapsed_ms <= 0.0 {
        return (state, IntroSkipAction::None);
    }

    let remaining_ms = remaining_ms - elapsed_ms;
    if remaining_ms <= 0.0 {
        (IntroSkipState::Skipped { since_ms: 0.0 }, IntroSkipAction::Skip)
    } else {
        (IntroSkipState::Countdown { remaining_ms }, IntroSkipAction::None)
    }
}

/// La pilule se rend-elle ? Pendant un saut, non : il a déjà été demandé.
pub fn show_skip_pill(state: IntroSkipState, visible: bool) -> bool {
    visible && !matches!(state, IntroSkipState::Skipped { .. })
}

/// Secondes affichées, rien quand la pilule est un simple bouton.
pub fn displayed_countdown(state: IntroSkipState) -> Option<f64> {
    match state {
        IntroSkipState::Countdown { remaining_ms } => Some(js_max(1.0, (remaining_ms / 1000.0).ceil())),
        _ => None,
    }
}
