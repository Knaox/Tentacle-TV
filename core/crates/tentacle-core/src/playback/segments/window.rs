//! LA fenêtre de segment — le prédicat qui existait en cinq copies.
//!
//! Portage à l'identique de `segmentWindow.ts` (shared) : on est « dans » un
//! segment de son début jusqu'à une seconde avant sa fin, et seulement une
//! fois la lecture VRAIMENT démarrée (les intros commencent à 0 : sans cette
//! garde, la pilule s'affichait sur l'écran de chargement et le saut partait
//! avant la première image).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::{ResolvedSegment, SegmentType, find_segment, find_segments};

/// La fenêtre se ferme UNE SECONDE avant la fin du segment : la position est
/// échantillonnée à gros grain (1 Hz web/TV) et un bouton encore affiché à
/// l'instant où la lecture sort d'elle-même du segment sauterait dans le vide.
pub const WINDOW_TAIL_MS: f64 = 1_000.0;

/// `has_started` : la lecture a réellement commencé (première image rendue).
pub fn is_in_segment_window(segment: Option<&ResolvedSegment>, position_ms: f64, has_started: bool) -> bool {
    let Some(segment) = segment.filter(|_| has_started) else {
        return false;
    };
    position_ms >= segment.start_ms && position_ms < segment.end_ms - WINDOW_TAIL_MS
}

/// Ordre de préséance quand deux fenêtres se chevauchent : ce qui se passe
/// MAINTENANT à l'écran l'emporte sur ce qui conclut (un récap collé à
/// l'intro, une intro qui mord sur un générique de fin).
const ACTIVE_PRIORITY: [SegmentType; 5] = [
    SegmentType::Recap,
    SegmentType::Intro,
    SegmentType::Commercial,
    SegmentType::Preview,
    SegmentType::Outro,
];

/// Le segment actif à cette position, ou rien.
///
/// ⚠️ TOUS les segments d'un type sont examinés, pas seulement le premier :
/// ne regarder que le premier laissait le générique FINAL muet (la scène
/// finie, plus rien pour sortir de minutes de défilement).
pub fn find_active_segment(
    segments: &[ResolvedSegment],
    position_ms: f64,
    has_started: bool,
) -> Option<&ResolvedSegment> {
    ACTIVE_PRIORITY.into_iter().find_map(|kind| {
        find_segments(segments, kind)
            .into_iter()
            .find(|segment| is_in_segment_window(Some(segment), position_ms, has_started))
    })
}

/// La phase de lecture, dérivée — utile au diagnostic et aux bancs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum PlaybackPhase {
    Idle,
    Recap,
    Intro,
    Content,
    Outro,
    PostCredits,
}

pub fn playback_phase(segments: &[ResolvedSegment], position_ms: f64, has_started: bool) -> PlaybackPhase {
    if !has_started {
        return PlaybackPhase::Idle;
    }
    match find_active_segment(segments, position_ms, has_started).map(|active| active.segment_type) {
        Some(SegmentType::Recap) => return PlaybackPhase::Recap,
        Some(SegmentType::Intro) => return PlaybackPhase::Intro,
        Some(SegmentType::Outro) => return PlaybackPhase::Outro,
        _ => {}
    }
    // Le PREMIER générique : c'est lui qui décide s'il y a une scène derrière.
    match find_segment(segments, SegmentType::Outro) {
        Some(outro) if outro.has_content_after && position_ms >= outro.end_ms => PlaybackPhase::PostCredits,
        _ => PlaybackPhase::Content,
    }
}
