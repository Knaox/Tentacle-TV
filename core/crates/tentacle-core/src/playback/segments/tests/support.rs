//! Ce que les tests de parité des passages partagent.

use serde::Deserialize;

use crate::playback::segments::{RawSegmentBounds, ResolvedSegment, SegmentBoundsByType, SegmentSource, SegmentType};

/// Un nombre de JavaScript mis à plat par le test de parité : tel quel s'il
/// est fini, sinon `"NaN"`, `"Infinity"` ou `"-Infinity"` (JSON ne les porte pas).
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum FlatNumber {
    Finite(f64),
    Text(String),
}

impl FlatNumber {
    pub fn value(&self) -> f64 {
        match self {
            Self::Finite(number) => *number,
            Self::Text(text) => match text.as_str() {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                other => panic!("nombre mis à plat inconnu : {other}"),
            },
        }
    }
}

/// L'égalité de deux nombres, NaN compris (`NaN == NaN` est faux).
pub fn same_number(left: f64, right: f64) -> bool {
    left == right || (left.is_nan() && right.is_nan())
}

/// Un segment résolu, source Jellyfin, sans rien après lui.
pub fn segment(kind: SegmentType, start_ms: f64, end_ms: f64) -> ResolvedSegment {
    ResolvedSegment {
        segment_type: kind,
        start_ms,
        end_ms,
        source: SegmentSource::Jellyfin,
        ends_at_media_end: false,
        has_content_after: false,
    }
}

pub fn bound(start_ms: f64, end_ms: f64, source: SegmentSource) -> RawSegmentBounds {
    RawSegmentBounds {
        start_ms,
        end_ms,
        source,
    }
}

/// `[...bounds.entries()]` : la table des bornes, à plat et dans l'ordre.
pub type Entries = Vec<(SegmentType, Vec<RawSegmentBounds>)>;

pub fn entries_of(bounds: &SegmentBoundsByType) -> Entries {
    bounds.entries().to_vec()
}
