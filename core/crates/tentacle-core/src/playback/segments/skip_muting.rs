//! Les règles qui décident si un bouton de saut se montre — au-delà de
//! l'arbitre, qui ne connaît que les segments et les réglages.
//!
//! Portage à l'identique de `skipMuting.ts` (shared). Pures : ni écran, ni
//! horloge, un banc les déroule.

use super::types::SegmentType;

/// Ce que l'arbitre a besoin de savoir d'une sourdine : « ce passage-là est-il
/// refusé », rien d'autre. Décrit par sa FORME : une liste de types comme la
/// table des refus (type → position du refus) y répondent — la coquille garde
/// la POSITION pour savoir quand lever le refus, l'arbitre n'a pas à la connaître.
pub trait MutedSegments {
    fn has(&self, kind: SegmentType) -> bool;
}

impl MutedSegments for [SegmentType] {
    fn has(&self, kind: SegmentType) -> bool {
        self.contains(&kind)
    }
}

impl MutedSegments for [(SegmentType, f64)] {
    fn has(&self, kind: SegmentType) -> bool {
        self.iter().any(|(muted, _)| *muted == kind)
    }
}

/// La CROIX a été cliquée sur ce type : le bouton sort de l'image, mais reste
/// atteignable tant que les contrôles du lecteur sont affichés. La croix veut
/// dire « ne me le propose plus », pas « je ne veux plus pouvoir le faire ».
/// `controls_visible` absent = surface sans habillage connu : on masque
/// complètement, faute de savoir quand le rendre.
pub fn is_segment_silenced<M: MutedSegments + ?Sized>(
    muted: &M,
    kind: SegmentType,
    controls_visible: Option<bool>,
) -> bool {
    muted.has(kind) && controls_visible != Some(true)
}

/// Tolérance sur le « retour en arrière » : une position échantillonnée à 1 Hz
/// peut arriver légèrement en deçà de la cible sans qu'on ait bougé.
pub const REWIND_TOLERANCE_MS: f64 = 1_000.0;

/// L'utilisateur est-il revenu DERRIÈRE la cible du dernier saut ?
///
/// L'état `skipped` masque la pilule le temps que la position rattrape. Mais
/// qui revient en arrière n'attend plus rien : il redemande son bouton. Sans
/// cette règle, la pilule restait muette jusqu'aux dix secondes du garde-fou.
pub fn has_rewound_past_skip(position_ms: f64, target_ms: Option<f64>) -> bool {
    target_ms.is_some_and(|target| position_ms < target - REWIND_TOLERANCE_MS)
}

/// Les sourdines que le RETOUR EN ARRIÈRE lève : revenir derrière l'endroit où
/// l'on a donné la croix, c'est rejouer le passage — on redemande son bouton.
/// Même règle et même tolérance que le saut ci-dessus.
///
/// `refused_at` : chaque passage refusé et la position où il l'a été, dans
/// l'ordre des refus. Rend les types à relever — vide dans le cas courant.
pub fn segments_rewound_into(refused_at: &[(SegmentType, f64)], position_ms: f64) -> Vec<SegmentType> {
    refused_at
        .iter()
        .filter(|(_, at)| has_rewound_past_skip(position_ms, Some(*at)))
        .map(|(kind, _)| *kind)
        .collect()
}

/// Les sourdines à lever à ce battement.
///
/// Hors séance : celles derrière lesquelles on est revenu. En séance Watch
/// Together : AUCUNE. La position n'y est pas la nôtre — une correction de
/// dérive ou le saut d'un autre membre ressemble à un rembobinage sans en être
/// un — et relever la sourdine relancerait un décompte que la salle venait de
/// refuser. Le refus tient donc jusqu'au changement d'épisode.
pub fn segments_to_release(
    refused_at: &[(SegmentType, f64)],
    position_ms: f64,
    group_session: bool,
) -> Vec<SegmentType> {
    if group_session {
        Vec::new()
    } else {
        segments_rewound_into(refused_at, position_ms)
    }
}
