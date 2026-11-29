//! La relecture PURE de `meta/<id>/segments.json`.
//!
//! Portage à l'identique de `playback/localSegments.ts` (offline-core). Trois
//! âges de fichier cohabitent sur les disques :
//!  1. le CONTRAT résolu v1 → relu tel quel ;
//!  2. l'ANCIEN format à trois payloads bruts → résolu ICI par la même
//!     fonction pure que le serveur (`resolve_playback_segments`) — aucune
//!     logique locale ;
//!  3. rien du tout (titre gardé il y a très longtemps) → résolution sur les
//!     seuls chapitres du DTO local.
//!
//! Un payload brut d'une forme étrangère vaut « absent » : il ne se lit pas à moitié.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::playback::js_number::js_round;
use crate::playback::segments::{
    ChapterMarker, PlaybackSegmentsResponse, SegmentSources, parse_playback_segments_response,
    resolve_playback_segments,
};

/// Ticks de Jellyfin par milliseconde.
const TICKS_PER_MS: f64 = 10_000.0;

/// Le DTO local du titre, réduit à ce que la résolution lit (champs de Jellyfin).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineLocalSegmentsItem {
    pub run_time_ticks: Option<f64>,
    pub chapters: Option<Vec<ChapterMarker>>,
}

/// `legacy.key ?? null`, lu dans le type que le résolveur attend.
fn legacy_payload<T: DeserializeOwned>(raw: Option<&Value>, key: &str) -> Option<T> {
    let payload = raw?.as_object()?.get(key).filter(|payload| !payload.is_null())?;
    serde_json::from_value(payload.clone()).ok()
}

/// `raw` : le fichier relu (`None` : absent) ; `item` : le DTO local du titre.
pub fn resolve_local_segments_payload(
    raw: Option<&Value>,
    item_id: &str,
    item: Option<&OfflineLocalSegmentsItem>,
) -> PlaybackSegmentsResponse {
    // 1. Le contrat v1, tel quel.
    if let Some(contract) = raw.and_then(parse_playback_segments_response) {
        return contract;
    }
    // 2/3. Ancien format ou fichier absent : la même résolution que le
    // serveur, nourrie de ce que le disque sait (payloads bruts, chapitres).
    let runtime_ms = item
        .and_then(|item| item.run_time_ticks)
        .filter(|ticks| *ticks > 0.0)
        .map_or(0.0, |ticks| js_round(ticks / TICKS_PER_MS));
    let sources = SegmentSources {
        media_segments: legacy_payload(raw, "mediaSegments"),
        plugin_dict: legacy_payload(raw, "pluginDict"),
        plugin_timestamps: legacy_payload(raw, "pluginTs"),
        chapters: item.and_then(|item| item.chapters.clone()),
        tail: None,
    };
    resolve_playback_segments(item_id, runtime_ms, &sources, "", None)
}
