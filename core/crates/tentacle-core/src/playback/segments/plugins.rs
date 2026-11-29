//! Les deux formats du greffon intro-skipper — l'avant-Media Segments.
//!
//! Portage à l'identique de `segmentPlugins.ts` (shared) : deux routes d'un
//! greffon historique, consultées seulement quand l'API native de Jellyfin
//! n'a rien dit. La PRIORITÉ entre sources reste chez l'appelant (`resolve`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bounds::{RawSegmentBounds, SegmentBoundsByType};
use super::types::{SegmentSource, SegmentType};

/// Bornes du greffon intro-skipper, en SECONDES, casse variable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct IntroSkipperBounds {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub start: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub end: Option<f64>,
    #[serde(default, rename = "Start", skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub upper_start: Option<f64>,
    #[serde(default, rename = "End", skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub upper_end: Option<f64>,
}

impl IntroSkipperBounds {
    /// `bounds.start ?? bounds.Start ?? 0`.
    pub(super) fn start_seconds(&self) -> f64 {
        self.start.or(self.upper_start).unwrap_or(0.0)
    }

    /// `bounds.end ?? bounds.End ?? 0`.
    pub(super) fn end_seconds(&self) -> f64 {
        self.end.or(self.upper_end).unwrap_or(0.0)
    }
}

/// Greffon : `GET /Episode/{id}/IntroSkipperSegments` (dictionnaire).
pub type IntroSkipperDictPayload = BTreeMap<String, Option<IntroSkipperBounds>>;

/// Greffon : `GET /Episode/{id}/Timestamps` (propriétés nommées).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct IntroSkipperTimestampsPayload {
    #[ts(optional = nullable)]
    pub introduction: Option<IntroSkipperBounds>,
    #[ts(optional = nullable)]
    pub credits: Option<IntroSkipperBounds>,
    #[ts(optional = nullable)]
    pub recap: Option<IntroSkipperBounds>,
    #[ts(optional = nullable)]
    pub preview: Option<IntroSkipperBounds>,
    #[ts(optional = nullable)]
    pub commercial: Option<IntroSkipperBounds>,
}

fn plugin_bounds_to_ms(bounds: Option<&IntroSkipperBounds>) -> Option<RawSegmentBounds> {
    let bounds = bounds?;
    let start = bounds.start_seconds();
    let end = bounds.end_seconds();
    if !start.is_finite() || !end.is_finite() || end <= 0.0 {
        return None;
    }
    Some(RawSegmentBounds {
        start_ms: start * 1000.0,
        end_ms: end * 1000.0,
        source: SegmentSource::Jellyfin,
    })
}

const DICT_KEYS: [(SegmentType, &str, &str); 5] = [
    (SegmentType::Intro, "Introduction", "introduction"),
    (SegmentType::Outro, "Credits", "credits"),
    (SegmentType::Recap, "Recap", "recap"),
    (SegmentType::Preview, "Preview", "preview"),
    (SegmentType::Commercial, "Commercial", "commercial"),
];

/// `payload[pascal] ?? payload[camel]` : une clé à `null` laisse la main à l'autre casse.
pub(super) fn dict_entry<'a>(
    payload: &'a IntroSkipperDictPayload,
    pascal: &str,
    camel: &str,
) -> Option<&'a IntroSkipperBounds> {
    let entry = |key: &str| payload.get(key).and_then(Option::as_ref);
    entry(pascal).or_else(|| entry(camel))
}

fn collect(fields: [(SegmentType, Option<&IntroSkipperBounds>); 5]) -> Option<SegmentBoundsByType> {
    let mut bounds = SegmentBoundsByType::default();
    for (kind, raw) in fields {
        if let Some(ms) = plugin_bounds_to_ms(raw) {
            bounds.set(kind, vec![ms]);
        }
    }
    (!bounds.is_empty()).then_some(bounds)
}

pub fn collect_dict(payload: Option<&IntroSkipperDictPayload>) -> Option<SegmentBoundsByType> {
    let payload = payload?;
    collect(DICT_KEYS.map(|(kind, pascal, camel)| (kind, dict_entry(payload, pascal, camel))))
}

pub fn collect_timestamps(payload: Option<&IntroSkipperTimestampsPayload>) -> Option<SegmentBoundsByType> {
    let payload = payload?;
    collect([
        (SegmentType::Intro, payload.introduction.as_ref()),
        (SegmentType::Outro, payload.credits.as_ref()),
        (SegmentType::Recap, payload.recap.as_ref()),
        (SegmentType::Preview, payload.preview.as_ref()),
        (SegmentType::Commercial, payload.commercial.as_ref()),
    ])
}
