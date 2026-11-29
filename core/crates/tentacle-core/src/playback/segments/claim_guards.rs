//! La garde de VRAISEMBLANCE des passages réclamés par les fournisseurs.
//!
//! Portage à l'identique de `claimGuards.ts` (shared). Un détecteur par
//! empreinte audio matche de la MUSIQUE, pas des images : un opening joué
//! pendant le générique de fin produit une « Intro » posée sur la fin de
//! l'épisode (mesuré le 30.08 sur Re:Zero S4E4, 23 min 30 : Intro 19:12 →
//! 20:00, à 82 % du fichier — « Passer l'intro » en plein épilogue).
//!
//! UNE règle : aucune vraie intro ne commence passé la MOITIÉ du média.
//!
//! ⚠️ Il n'y a PAS de règle « l'Outro chevauchant tombe avec elle » : sur ce
//! même épisode, l'Outro posé sur la même zone décrivait le VRAI générique, et
//! la scène qu'il révèle existe. Une étiquette absurde n'invalide pas sa
//! voisine. La garde passe APRÈS les chapitres et AVANT le verdict des
//! vignettes.

use super::bounds::{RawSegmentBounds, SegmentBoundsByType};
use super::types::SegmentType;

/// Une intro qui commence passé cette part du média n'en est pas une.
pub const INTRO_MAX_START_RATIO: f64 = 0.5;

/// Applique la garde, en place. Durée inconnue : on ne juge rien.
pub fn apply_claim_guards(bounds: &mut SegmentBoundsByType, runtime_ms: f64) {
    if runtime_ms <= 0.0 {
        return;
    }
    let Some(intros) = bounds.get(SegmentType::Intro).filter(|intros| !intros.is_empty()) else {
        return;
    };

    let kept: Vec<RawSegmentBounds> = intros
        .iter()
        .filter(|intro| intro.start_ms <= runtime_ms * INTRO_MAX_START_RATIO)
        .copied()
        .collect();
    if kept.len() == intros.len() {
        return;
    }
    if kept.is_empty() {
        bounds.delete(SegmentType::Intro);
    } else {
        bounds.set(SegmentType::Intro, kept);
    }
}
