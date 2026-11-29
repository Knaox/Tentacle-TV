//! LE moteur d'enchaînement d'épisode — un réducteur pur.
//!
//! Portage à l'identique de `autoNextEngine.ts` (shared). Les trois réglages
//! sont STRICTEMENT indépendants :
//!  - `nextCard` gouverne l'AFFICHAGE de la fiche (c'est l'arbitre qui le lit) ;
//!  - `nextCountdown` gouverne le MINUTEUR : sans lui, la fiche est une simple
//!    proposition ; avec lui mais sans `nextAutoPlay`, il va au bout et il ne
//!    se passe rien ;
//!  - `nextAutoPlay` gouverne l'ACTE : à l'expiration, l'effet `nextEpisode`
//!    est émis — une seule fois.
//!
//! Le refus vaut pour L'ÉPISODE en cours et se réarme au changement d'item.
//! Il y a DEUX refus, un par surface : écarter la carte du générique ne
//! renonce pas à la suite — l'affiche de fin garde son tour, avec un décompte
//! neuf ; la croix de l'AFFICHE est l'autre refus. Un troisième geste,
//! l'annulation de séance (Watch Together), tue le MINUTEUR sans toucher aux
//! surfaces.
//!
//! L'éligibilité est calculée PAR L'APPELANT avec le même sélecteur que
//! l'arbitre : le moteur ne connaît ni position ni segments, il ne peut donc
//! pas diverger de l'affichage.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::{js_max, js_min};

/// Le décompte livré : un DÉFAUT — la durée est réglable (`nextCountdownMs`),
/// et le moteur la raccourcit quand il le faut.
pub const NEXT_COUNTDOWN_MS: f64 = 10_000.0;

/// Ce qu'on garde devant soi : le décompte doit expirer AVANT la fin du
/// média, jamais après. Sans cette marge, une fiche parue quatre secondes
/// avant la fin décomptait dix secondes : l'enchaînement partait six secondes
/// plus tard, sur un écran de fin qu'on regardait sans comprendre.
pub const NEXT_COUNTDOWN_END_MARGIN_MS: f64 = 500.0;

/// La durée réellement décomptée : le réglage, ou ce que le média peut encore
/// offrir. `remaining_media_ms` inconnu (0 ou moins) → le réglage, faute de mieux.
pub fn armed_countdown_ms(configured_ms: f64, remaining_media_ms: f64) -> f64 {
    if !remaining_media_ms.is_finite() || remaining_media_ms <= 0.0 {
        return configured_ms;
    }
    js_max(
        0.0,
        js_min(configured_ms, remaining_media_ms - NEXT_COUNTDOWN_END_MARGIN_MS),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum AutoNextPhase {
    Idle,
    Card,
    Final,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AutoNextState {
    pub phase: AutoNextPhase,
    /// ms restantes du minuteur, `null` = aucun minuteur en cours.
    pub remaining_ms: Option<f64>,
    /// La durée dont ce minuteur est PARTI — celle que la barre de progression
    /// mesure. Distincte du réglage : le moteur la raccourcit quand la fin du
    /// média approche.
    pub armed_ms: Option<f64>,
    /// La croix a été donnée pour CET épisode — sur la carte ou la pilule.
    pub dismissed: bool,
    /// La croix de l'AFFICHE DE FIN — un autre refus, une autre surface.
    pub final_dismissed: bool,
    /// Le décompte est annulé pour l'épisode (refus en séance Watch Together) :
    /// plus aucun minuteur ne s'arme, mais les surfaces restent des propositions.
    pub countdown_canceled: bool,
    /// L'effet a déjà été émis (le temps que la navigation aboutisse).
    pub chained: bool,
    pub for_item_id: Option<String>,
}

/// L'état de repos (`AUTO_NEXT_IDLE`).
pub fn auto_next_idle() -> AutoNextState {
    AutoNextState {
        phase: AutoNextPhase::Idle,
        remaining_ms: None,
        armed_ms: None,
        dismissed: false,
        final_dismissed: false,
        countdown_canceled: false,
        chained: false,
        for_item_id: None,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AutoNextInput {
    Frame {
        /// Le déclencheur de la carte est franchi (sélecteur partagé).
        eligible: bool,
        /// La lecture est arrivée au bout (EOF) — l'écran de fin.
        ended: bool,
        elapsed_ms: f64,
        /// Ce qu'il reste de média, en ms. Lu UNIQUEMENT à l'armement ; absent :
        /// le réglage, tel quel.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional = nullable)]
        remaining_media_ms: Option<f64>,
    },
    Item {
        item_id: String,
    },
    Dismiss,
    DismissFinal,
    CancelCountdown,
    PlayNow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AutoNextEffect {
    None,
    NextEpisode,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AutoNextConfig {
    pub has_next_episode: bool,
    pub next_countdown: bool,
    pub next_auto_play: bool,
    /// Durée voulue du décompte. Absente : la valeur livrée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub next_countdown_ms: Option<f64>,
}

/// Secondes affichées sur la fiche, rien = pas d'échéance annoncée.
pub fn displayed_next_countdown(state: &AutoNextState) -> Option<f64> {
    state
        .remaining_ms
        .map(|remaining| js_max(0.0, (remaining / 1000.0).ceil()))
}

/// L'état sans minuteur, dans cette phase.
fn without_timer(state: &AutoNextState, phase: AutoNextPhase) -> AutoNextState {
    AutoNextState {
        phase,
        remaining_ms: None,
        armed_ms: None,
        ..state.clone()
    }
}

pub fn decide_auto_next(
    state: &AutoNextState,
    input: &AutoNextInput,
    config: &AutoNextConfig,
) -> (AutoNextState, AutoNextEffect) {
    let unchanged = || (state.clone(), AutoNextEffect::None);
    let (eligible, ended, elapsed_ms, remaining_media_ms) = match input {
        AutoNextInput::Item { item_id } => {
            // Nouvel épisode : tout se réarme, le refus ne suit pas.
            if state.for_item_id.as_deref() == Some(item_id.as_str()) {
                return unchanged();
            }
            let fresh = AutoNextState {
                for_item_id: Some(item_id.clone()),
                ..auto_next_idle()
            };
            return (fresh, AutoNextEffect::None);
        }
        AutoNextInput::Dismiss => {
            let next = AutoNextState {
                dismissed: true,
                ..without_timer(state, AutoNextPhase::Idle)
            };
            return (next, AutoNextEffect::None);
        }
        AutoNextInput::DismissFinal => {
            let next = AutoNextState {
                final_dismissed: true,
                ..without_timer(state, AutoNextPhase::Idle)
            };
            return (next, AutoNextEffect::None);
        }
        AutoNextInput::CancelCountdown => {
            // La phase reste : la surface demeure une proposition, seul l'acte meurt.
            let next = AutoNextState {
                countdown_canceled: true,
                ..without_timer(state, state.phase)
            };
            return (next, AutoNextEffect::None);
        }
        AutoNextInput::PlayNow => {
            if state.chained || !config.has_next_episode {
                return unchanged();
            }
            let next = AutoNextState {
                chained: true,
                ..without_timer(state, state.phase)
            };
            return (next, AutoNextEffect::NextEpisode);
        }
        AutoNextInput::Frame {
            eligible,
            ended,
            elapsed_ms,
            remaining_media_ms,
        } => (*eligible, *ended, *elapsed_ms, *remaining_media_ms),
    };

    // ── Battement de cadre ──
    // Chaque surface n'obéit qu'à SON refus : la carte au sien, l'affiche de
    // fin au sien — écarter l'une n'a jamais éteint l'autre.
    let refused = if ended { state.final_dismissed } else { state.dismissed };
    let active = config.has_next_episode && !refused && !state.chained;
    if !active || (!eligible && !ended) {
        // Hors fenêtre (ou refusé) : le minuteur retombe, prêt à se réarmer.
        if state.phase == AutoNextPhase::Idle && state.remaining_ms.is_none() {
            return unchanged();
        }
        return (without_timer(state, AutoNextPhase::Idle), AutoNextEffect::None);
    }

    let phase = if ended {
        AutoNextPhase::Final
    } else {
        AutoNextPhase::Card
    };

    // Armement au front d'entrée dans la fenêtre. L'escalade carte → écran de
    // fin CONSERVE le minuteur en cours : la fin du média n'offre pas un
    // sursis. À l'EOF en revanche, un armement NEUF (carte refusée puis
    // affiche) prend la durée réglée ENTIÈRE : le média est fini, la marge
    // « expirer avant la fin » n'a plus d'objet — sans quoi un runtime de
    // contrat plus court que le fichier armait un décompte de zéro seconde.
    let mut remaining_ms = state.remaining_ms;
    let mut armed_ms = state.armed_ms;
    if state.phase == AutoNextPhase::Idle {
        let configured = config.next_countdown_ms.unwrap_or(NEXT_COUNTDOWN_MS);
        remaining_ms = (config.next_countdown && !state.countdown_canceled).then(|| {
            if ended {
                configured
            } else {
                armed_countdown_ms(configured, remaining_media_ms.unwrap_or(0.0))
            }
        });
        armed_ms = remaining_ms;
    }

    let Some(armed_remaining) = remaining_ms else {
        if state.phase == phase && state.remaining_ms.is_none() {
            return unchanged();
        }
        return (without_timer(state, phase), AutoNextEffect::None);
    };

    let remaining = armed_remaining - js_max(0.0, elapsed_ms);
    if remaining > 0.0 {
        let next = AutoNextState {
            phase,
            remaining_ms: Some(remaining),
            armed_ms,
            ..state.clone()
        };
        return (next, AutoNextEffect::None);
    }

    // Expiration : l'acte n'appartient qu'à `nextAutoPlay`, et une seule fois.
    if config.next_auto_play {
        let next = AutoNextState {
            chained: true,
            ..without_timer(state, phase)
        };
        return (next, AutoNextEffect::NextEpisode);
    }
    (without_timer(state, phase), AutoNextEffect::None)
}
