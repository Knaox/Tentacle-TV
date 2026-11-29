//! La normalisation HISTORIQUE des segments d'intro et de générique, en secondes.
//!
//! Portage à l'identique de la fonction pure `normalizeSkipSegments`
//! (`useIntroSkipper.ts`, api-client) — partagée entre les requêtes au
//! serveur et la lecture locale du bureau (`segments.json` de l'instantané).
//! Ordre de priorité :
//! 1. l'API Media Segments native de Jellyfin ;
//! 2. le greffon intro-skipper — dictionnaire ;
//! 3. le greffon intro-skipper — propriétés nommées ;
//! 4. les chapitres nommés « Intro » / « Credits ».
//!
//! ⚠️ Ce n'est PAS le résolveur (`resolve.rs`) : aucune garde, aucun
//! assainissement, des secondes — le format d'avant, porté tel quel.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::chapters::ChapterMarker;
use super::plugins::{IntroSkipperBounds, IntroSkipperDictPayload, IntroSkipperTimestampsPayload, dict_entry};
use super::resolve::{JellyfinMediaSegmentDto, MediaSegmentsPayload};
use crate::playback::js_number::js_truthy;

/// 1 tick Jellyfin = 100 ns → 10 000 000 ticks par seconde (`constants.ts`, shared).
pub const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Un passage, en SECONDES (`types/media.ts`, shared).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SegmentTimestamps {
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SkipSegments {
    pub intro: Option<SegmentTimestamps>,
    pub credits: Option<SegmentTimestamps>,
}

/// Payloads BRUTS des trois sources de segments — même forme que le
/// `segments.json` persisté par l'instantané du bureau pour la lecture locale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct RawSkipSources {
    #[ts(optional = nullable)]
    pub media_segments: Option<MediaSegmentsPayload>,
    #[ts(optional = nullable)]
    pub plugin_dict: Option<IntroSkipperDictPayload>,
    #[ts(optional = nullable)]
    pub plugin_ts: Option<IntroSkipperTimestampsPayload>,
}

/// Lit début et fin d'un objet du greffon, dans les deux casses.
fn seg(bounds: Option<&IntroSkipperBounds>) -> Option<SegmentTimestamps> {
    let bounds = bounds?;
    let (start, end) = (bounds.start_seconds(), bounds.end_seconds());
    (end > 0.0).then_some(SegmentTimestamps { start, end })
}

/// Un segment natif, en secondes. Des ticks absents valent NaN (`undefined / n`).
fn native_seconds(item: &JellyfinMediaSegmentDto) -> SegmentTimestamps {
    SegmentTimestamps {
        start: item.start_ticks.unwrap_or(f64::NAN) / TICKS_PER_SECOND,
        end: item.end_ticks.unwrap_or(f64::NAN) / TICKS_PER_SECOND,
    }
}

pub fn normalize_skip_segments(raw: &RawSkipSources, chapters: Option<&[ChapterMarker]>) -> SkipSegments {
    let native = raw
        .media_segments
        .as_ref()
        .and_then(|payload| payload.items.as_deref())
        .filter(|items| !items.is_empty());
    if let Some(items) = native {
        let first = |kind: &str| {
            items
                .iter()
                .find(|item| item.segment_type.as_deref() == Some(kind))
                .map(native_seconds)
        };
        return SkipSegments {
            intro: first("Intro"),
            credits: first("Outro"),
        };
    }

    // Les clés peuvent être en PascalCase (« Introduction », « Credits ») ou en camelCase.
    let dict = raw.plugin_dict.as_ref().filter(|dict| {
        dict.values()
            .any(|bounds| bounds.is_some_and(|bounds| bounds.end_seconds() > 0.0))
    });
    if let Some(dict) = dict {
        return SkipSegments {
            intro: seg(dict_entry(dict, "Introduction", "introduction")),
            credits: seg(dict_entry(dict, "Credits", "credits")),
        };
    }

    let timestamps = raw
        .plugin_ts
        .as_ref()
        .filter(|ts| ts.introduction.is_some() || ts.credits.is_some());
    if let Some(ts) = timestamps {
        return SkipSegments {
            intro: seg(ts.introduction.as_ref()),
            credits: seg(ts.credits.as_ref()),
        };
    }

    parse_chapters(chapters)
}

fn parse_chapters(chapters: Option<&[ChapterMarker]>) -> SkipSegments {
    let mut found = SkipSegments::default();
    let Some(chapters) = chapters.filter(|chapters| chapters.len() >= 2) else {
        return found;
    };

    for (index, chapter) in chapters.iter().enumerate() {
        // Un chapitre sans nom (`null`) ferait lever le TypeScript : ici, il ne nomme rien.
        let name = chapter.name.as_deref().unwrap_or_default().to_lowercase();
        let start = chapter.start_position_ticks / TICKS_PER_SECOND;
        let next_start = chapters
            .get(index + 1)
            .map(|next| next.start_position_ticks / TICKS_PER_SECOND);

        if found.intro.is_none() && (name.contains("intro") || name.contains("opening")) {
            // `&& nextStartSec` : un suivant à 0 (ou NaN) ne borne rien.
            if let Some(end) = next_start.filter(|next| js_truthy(*next)) {
                found.intro = Some(SegmentTimestamps { start, end });
            }
        }
        if name.contains("credit") || name.contains("ending") || name.contains("outro") {
            found.credits = Some(SegmentTimestamps {
                start,
                end: next_start.unwrap_or(start + 120.0),
            });
        }
    }
    found
}
