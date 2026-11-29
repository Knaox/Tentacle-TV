//! L'arbitre d'overlay : UN SEUL overlay à la fois, décidé au même endroit
//! pour toutes les surfaces.
//!
//! Portage à l'identique de `overlayArbiter.ts` (shared). Règles validées :
//!  - priorité : bouton de saut > carte épisode suivant ;
//!  - le bouton de GÉNÉRIQUE n'apparaît que quand « passer » veut dire autre
//!    chose qu'« épisode suivant » — scène post-générique, ou pas d'épisode
//!    suivant. Sinon la CARTE occupe seule le générique, dès son début ;
//!  - sans segment Outro connu : repli temporel « avant la fin » pour la
//!    carte SEULEMENT — jamais un bouton de saut sans donnée ;
//!  - l'écran de fin est une autre surface à un autre moment : son PROPRE
//!    réglage (`nextFinalCard`), son PROPRE refus (`finalCard`).
//!
//! Les décomptes vivent dans les réducteurs (`intro_skip.rs`,
//! `auto_next.rs`) — l'arbitre ne fait que les afficher. `Commercial` est
//! résolu mais n'a pas de réglage : aucun overlay pour lui.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::next_triggers::{AutoNextEligibilityInput, auto_next_eligible, next_episode_reachable};
use super::settings::SegmentAction;
use super::skip_candidate::{SkipAction, SkipCandidate, SkipLabelKey, find_skip_candidate};
use super::skip_muting::MutedSegments;
use super::types::SegmentType;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerOverlay {
    None,
    Skip {
        segment_type: SegmentType,
        label_key: SkipLabelKey,
        action: SkipAction,
        /// Secondes affichées, `null` = bouton sans décompte.
        countdown_seconds: Option<f64>,
        /// Ce passage part-il TOUT SEUL ? Distinct de `countdownSeconds` : un
        /// saut automatique dont on a éteint l'affichage du décompte n'affiche
        /// aucune seconde. Les téléviseurs en ont besoin pour donner le focus
        /// au bouton UTILE, et offrir un refus même sans décompte visible.
        auto: bool,
        /// La croix a-t-elle encore un office ? Non, une fois le passage mis
        /// en sourdine : le bouton ne reparaît alors QUE dans l'habillage, où
        /// il n'y a plus rien à refuser.
        dismissible: bool,
    },
    NextCard {
        countdown_seconds: Option<f64>,
        /// `true` = écran de fin (le média est terminé), `false` = carte du générique.
        #[serde(rename = "final")]
        is_final: bool,
    },
    /// La PILULE « aller à l'épisode suivant » — même bouton que les sauts.
    /// Elle existe parce que la fiche ne peut pas tout couvrir : pendant une
    /// scène post-générique, la carte se retire, et l'accès à la suite doit
    /// rester atteignable. Refusée, elle rejoint la règle commune : plus rien
    /// sur l'image nue, atteignable le temps de l'habillage, sans croix.
    NextButton {
        dismissible: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OverlayDismissals {
    /// Les passages refusés, par type (`Partial<Record<SegmentType, boolean>>`).
    pub segments: BTreeMap<SegmentType, bool>,
    pub next_card: bool,
    /// Le refus de l'AFFICHE de fin — distinct de celui de la carte/pilule.
    pub final_card: bool,
}

/// Décomptes tenus par les réducteurs, déjà en secondes affichables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OverlayCountdowns {
    pub skip: Option<f64>,
    pub next: Option<f64>,
}

/// Ce que lit l'arbitre (`ArbiterInput`) : le cadre de l'éligibilité — donc
/// celui du candidat de saut —, et ce qui ne regarde que l'affichage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OverlayArbiterInput {
    #[serde(flatten)]
    pub eligibility: AutoNextEligibilityInput,
    /// La lecture est ARRIVÉE au bout (EOF), pas simplement en pause.
    pub playback_ended: bool,
    /// Les contrôles du lecteur sont-ils à l'écran ? (la pilule refusée n'existe que là).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub controls_visible: Option<bool>,
    /// Les passages mis en sourdine — ils gouvernent la croix, pas l'affichage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub muted_segments: Option<Vec<SegmentType>>,
    pub dismissed: OverlayDismissals,
    pub countdowns: OverlayCountdowns,
}

fn skip_overlay(candidate: &SkipCandidate, countdowns: &OverlayCountdowns, dismissible: bool) -> PlayerOverlay {
    let auto = candidate.settings.action == SegmentAction::Auto;
    PlayerOverlay::Skip {
        segment_type: candidate.segment.segment_type,
        label_key: candidate.label_key,
        action: candidate.action,
        countdown_seconds: countdowns.skip.filter(|_| auto && candidate.settings.countdown_visible),
        auto,
        dismissible,
    }
}

pub fn arbitrate_overlay(input: &OverlayArbiterInput) -> PlayerOverlay {
    let frame = &input.eligibility.frame;
    let (next, dismissed, countdowns) = (&frame.settings.next, &input.dismissed, &input.countdowns);
    let next_countdown = countdowns.next.filter(|_| next.next_countdown);

    // 1. Fin de lecture : l'écran de fin — son réglage, son refus, jamais ceux
    //    de la fiche du générique. Quand il ne paraît pas, la SORTIE appartient
    //    au lecteur, pas à l'arbitre.
    if input.playback_ended {
        if frame.has_next_episode && next.next_final_card && !dismissed.final_card {
            return PlayerOverlay::NextCard {
                countdown_seconds: next_countdown,
                is_final: true,
            };
        }
        return PlayerOverlay::None;
    }

    // 2. Un bouton de saut candidat ? Il bat la carte — sauf refus du passage.
    let candidate = find_skip_candidate(frame);
    let muted = |kind: SegmentType| input.muted_segments.as_deref().is_some_and(|muted| muted.has(kind));
    if let Some(candidate) = &candidate {
        let kind = candidate.segment.segment_type;
        if !dismissed.segments.get(&kind).copied().unwrap_or(false) {
            return skip_overlay(candidate, countdowns, !muted(kind));
        }
    }

    let chainable = frame.has_next_episode && frame.has_started;

    // 3. La carte « à suivre ». L'éligibilité vient du sélecteur PARTAGÉ avec
    //    le minuteur : la carte et le décompte ne peuvent plus se contredire.
    if chainable && next.next_card && !dismissed.next_card && auto_next_eligible(&input.eligibility) {
        return PlayerOverlay::NextCard {
            countdown_seconds: next_countdown,
            is_final: false,
        };
    }

    // 4. La pilule, quand la carte ne parle pas — fiche éteinte, refusée, ou
    //    hors de sa fenêtre parce qu'une scène post-générique passe.
    if chainable
        && next_episode_reachable(
            frame.position_ms,
            input.eligibility.runtime_ms,
            &frame.segments,
            next,
            input.eligibility.library_id.as_deref(),
        )
    {
        // Le refus de la suite est UN SEUL refus, qu'il vienne de la carte ou
        // de la pilule : qui a écarté l'une ne veut pas voir l'autre revenir.
        let refused_next = dismissed.next_card;
        // Un passage REFUSÉ demande le silence, et la pilule le doit aussi :
        // sans cela, croiser « aller à la scène post-générique » faisait
        // surgir « aller à l'épisode suivant » au même endroit, dans la
        // seconde. Elle reste atteignable avec l'habillage.
        let hushed = candidate
            .as_ref()
            .is_some_and(|candidate| muted(candidate.segment.segment_type));
        if !refused_next && !hushed {
            return PlayerOverlay::NextButton { dismissible: true };
        }
        if input.controls_visible == Some(true) {
            return PlayerOverlay::NextButton {
                dismissible: !refused_next,
            };
        }
    }

    PlayerOverlay::None
}
