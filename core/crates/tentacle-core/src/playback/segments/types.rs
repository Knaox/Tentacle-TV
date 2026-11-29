//! Le contrat des segments de lecture — version 1.
//!
//! Portage à l'identique de `segmentTypes.ts` (shared). C'est LA forme que
//! tout le monde consomme : le résolveur la produit, les lecteurs la lisent,
//! l'instantané hors ligne la persiste telle quelle. Toutes les positions sont
//! en MILLISECONDES depuis le début du média — jamais des ticks Jellyfin,
//! jamais des secondes : la conversion se fait aux frontières.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js_math::js_min;
use crate::playback::js_number::js_round;

/// 1 tick Jellyfin = 100 ns → 10 000 ticks par milliseconde.
pub const TICKS_PER_MS: f64 = 10_000.0;

/// Les cinq types que Jellyfin sait signaler (API Media Segments 10.10+).
/// ⚠️ Ces noms traversent le réseau : ils ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum SegmentType {
    Intro,
    Outro,
    Recap,
    Preview,
    Commercial,
}

pub const SEGMENT_TYPES: [SegmentType; 5] = [
    SegmentType::Intro,
    SegmentType::Outro,
    SegmentType::Recap,
    SegmentType::Preview,
    SegmentType::Commercial,
];

impl SegmentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Intro => "Intro",
            Self::Outro => "Outro",
            Self::Recap => "Recap",
            Self::Preview => "Preview",
            Self::Commercial => "Commercial",
        }
    }

    /// Le type que nomme cette chaîne, à la casse près — sinon rien.
    pub fn parse(value: &str) -> Option<Self> {
        SEGMENT_TYPES.into_iter().find(|kind| kind.as_str() == value)
    }
}

/// `isSegmentType` sur une valeur venue de l'extérieur : le type qu'elle nomme.
pub fn segment_type_of(value: &Value) -> Option<SegmentType> {
    value.as_str().and_then(SegmentType::parse)
}

pub fn is_segment_type(value: &Value) -> bool {
    segment_type_of(value).is_some()
}

pub const PLAYBACK_SEGMENTS_VERSION: f64 = 1.0;

/// Un générique qui s'arrête à moins de 15 s du bout s'arrête « à la fin » :
/// ce qui reste n'est pas une scène post-générique, c'est la queue du fichier.
pub const POST_CREDITS_THRESHOLD_MS: f64 = 15_000.0;

/// La durée minimale de ce qui MÉRITE d'être appelé une scène post-générique.
/// Distinct du seuil ci-dessus : celui-là dit « le segment touche la fin »,
/// celui-ci « il y a quelque chose à voir ». Entre les deux, la zone grise —
/// un fondu, un logo de studio — qu'on ne vend pas comme une scène.
pub const POST_CREDITS_MIN_MS: f64 = 20_000.0;

/// Sous cette durée, un « générique de fin » n'en est pas un — pour un long
/// métrage. Mesuré : Iron Man et Far From Home portent un Outro de 17 s, la
/// queue noire du fichier trouvée par un détecteur d'images noires.
pub const MIN_CREDIBLE_OUTRO_MS: f64 = 45_000.0;

/// Le même plancher, proportionnel : il sauve les formats courts (Malcolm,
/// 44 s sur 22:23 ; How I Met Your Mother, 27 s sur 21:42 — de VRAIS
/// génériques) et rejette toujours les fausses détections (≈ 0,2 %).
pub const MIN_CREDIBLE_OUTRO_RATIO: f64 = 0.01;

/// Le plancher effectif d'un générique crédible, pour une durée donnée.
pub fn min_credible_outro_ms(runtime_ms: f64) -> f64 {
    if runtime_ms > 0.0 {
        js_min(MIN_CREDIBLE_OUTRO_MS, runtime_ms * MIN_CREDIBLE_OUTRO_RATIO)
    } else {
        MIN_CREDIBLE_OUTRO_MS
    }
}

/// D'où vient une borne : segments Jellyfin (natif ou greffon), chapitres
/// nommés, analyse de fin de média (« frames » : les vignettes ; « audio » ne
/// naît plus, mais un verdict rangé avant ou un instantané hors ligne le
/// porte encore). Champ ADDITIF : personne ne branche dessus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SegmentSource {
    Jellyfin,
    Chapters,
    Frames,
    Audio,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ResolvedSegment {
    #[serde(rename = "type")]
    pub segment_type: SegmentType,
    pub start_ms: f64,
    pub end_ms: f64,
    pub source: SegmentSource,
    /// `endMs` touche la fin du média (au seuil `POST_CREDITS_THRESHOLD_MS` près).
    pub ends_at_media_end: bool,
    /// Il reste quelque chose à voir après ce segment — une scène post-générique.
    pub has_content_after: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackSegmentsResponse {
    #[ts(type = "1")]
    pub version: f64,
    pub item_id: String,
    /// Durée du média en ms ; 0 quand elle n'a pas pu être établie.
    pub runtime_ms: f64,
    pub segments: Vec<ResolvedSegment>,
    /// La bibliothèque du média, `null` si inconnue. Elle voyage ICI : le
    /// contrat est déjà persisté tel quel dans l'instantané hors ligne, les
    /// règles « avant la fin » par bibliothèque marchent donc hors ligne.
    pub library_id: Option<String>,
    /// Horodatage ISO de la résolution — injecté par l'appelant, jamais lu ici.
    pub resolved_at: String,
    /// Une analyse des vignettes tourne en arrière-plan : le client redemande
    /// le contrat de temps en temps. Absent : « rien en cours ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub analysis_pending: Option<bool>,
}

/// La réponse « rien » : média sans segments, serveur trop ancien, hors ligne sec.
pub fn empty_playback_segments(
    item_id: &str,
    resolved_at: &str,
    runtime_ms: f64,
    library_id: Option<&str>,
) -> PlaybackSegmentsResponse {
    PlaybackSegmentsResponse {
        version: PLAYBACK_SEGMENTS_VERSION,
        item_id: item_id.to_owned(),
        runtime_ms,
        segments: Vec::new(),
        library_id: library_id.map(str::to_owned),
        resolved_at: resolved_at.to_owned(),
        analysis_pending: None,
    }
}

pub fn find_segment(segments: &[ResolvedSegment], kind: SegmentType) -> Option<&ResolvedSegment> {
    segments.iter().find(|segment| segment.segment_type == kind)
}

/// TOUS les segments d'un type, dans l'ordre de lecture. Un média peut en
/// porter deux du même type (le modèle de Plex : générique, scène
/// post-générique, générique FINAL) : le second ne doit pas être écrasé.
pub fn find_segments(segments: &[ResolvedSegment], kind: SegmentType) -> Vec<&ResolvedSegment> {
    segments.iter().filter(|segment| segment.segment_type == kind).collect()
}

/// `typeof v === "number" && Number.isFinite(v)`.
fn finite_number(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64).filter(|number| number.is_finite())
}

fn parse_segment(raw: &Value) -> Option<ResolvedSegment> {
    let fields = raw.as_object()?;
    let segment_type = fields.get("type").and_then(segment_type_of)?;
    let start_ms = finite_number(fields.get("startMs"))?;
    let end_ms = finite_number(fields.get("endMs"))?;
    if end_ms <= start_ms {
        return None;
    }
    let source = match fields.get("source").and_then(Value::as_str) {
        Some("chapters") => SegmentSource::Chapters,
        Some("frames") => SegmentSource::Frames,
        Some("audio") => SegmentSource::Audio,
        _ => SegmentSource::Jellyfin,
    };
    Some(ResolvedSegment {
        segment_type,
        start_ms,
        end_ms,
        source,
        ends_at_media_end: fields.get("endsAtMediaEnd") == Some(&Value::Bool(true)),
        has_content_after: fields.get("hasContentAfter") == Some(&Value::Bool(true)),
    })
}

/// Relit le contrat depuis le monde extérieur — réponse HTTP, `segments.json`
/// de l'instantané hors ligne. Rien si ce n'en est pas un (autre version,
/// forme étrangère). Les segments illisibles sont écartés un à un, jamais
/// toute la réponse.
pub fn parse_playback_segments_response(raw: &Value) -> Option<PlaybackSegmentsResponse> {
    let fields = raw.as_object()?;
    if fields.get("version").and_then(Value::as_f64) != Some(PLAYBACK_SEGMENTS_VERSION) {
        return None;
    }
    let item_id = fields.get("itemId").and_then(Value::as_str)?;
    let segments = fields.get("segments").and_then(Value::as_array)?;
    let runtime_ms = finite_number(fields.get("runtimeMs"))
        .filter(|runtime| *runtime > 0.0)
        .map_or(0.0, js_round);
    Some(PlaybackSegmentsResponse {
        version: PLAYBACK_SEGMENTS_VERSION,
        item_id: item_id.to_owned(),
        runtime_ms,
        segments: segments.iter().filter_map(parse_segment).collect(),
        library_id: fields
            .get("libraryId")
            .and_then(Value::as_str)
            .filter(|library| !library.is_empty())
            .map(str::to_owned),
        resolved_at: fields
            .get("resolvedAt")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        // Posé seulement s'il est vrai, comme le TypeScript.
        analysis_pending: (fields.get("analysisPending") == Some(&Value::Bool(true))).then_some(true),
    })
}
