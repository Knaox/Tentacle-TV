//! Les droits de mise de côté, tels que `GET /api/downloads/capabilities` les
//! rend — et tels que la photo de session hors ligne les conserve.
//!
//! Portage à l'identique de `sync/capabilities.ts` (offline-core). Deux
//! droits, pas un : le REMUX recopie l'image (palier `pmax`), l'ALLÉGÉ la
//! recompresse. Seul le second est une conversion de média au sens de
//! Jellyfin. Les confondre fermait le hors ligne d'un MKV sur iPhone à tout
//! compte sans mode Allégé, alors que rien n'y était dégradé.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_json::JsValue;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineDownloadCapabilities {
    pub downloads: bool,
    /// Le palier `pmax` — l'image telle quelle, dans un MP4.
    pub remux_downloads: bool,
    /// Les paliers qui recompressent : 1080p / 720p / 480p.
    pub light_downloads: bool,
    /// Le serveur peut-il CONVERTIR l'audio ? Le remux sort toujours de
    /// l'AAC : sans ce droit, une source sans piste AAC arriverait muette.
    pub audio_conversion: bool,
    /// Paliers que le serveur sert (`pmax` = qualité d'origine en MP4). Champ
    /// additif : un serveur qui ne l'annonce pas connaît les trois paliers
    /// historiques, et pas `pmax`.
    pub light_presets: Vec<String>,
}

/// Les trois paliers de toujours, pour un serveur qui n'en annonce pas.
pub const DEFAULT_LIGHT_PRESETS: [&str; 3] = ["p1080", "p720", "p480"];

/// Aucun droit (`NO_CAPABILITIES`).
pub fn no_capabilities() -> OfflineDownloadCapabilities {
    OfflineDownloadCapabilities::default()
}

/// Lecture prudente : tout ce qui n'est pas explicitement `true` vaut `false`.
///
/// Sauf les deux champs NÉS APRÈS le serveur d'en face : un serveur ancien ne
/// les annonce pas ; les lire à `false` retirerait le remux à des comptes qui
/// l'ont aujourd'hui. Absents, ils suivent donc `lightDownloads`.
pub fn parse_capabilities(raw: Option<&JsValue>) -> OfflineDownloadCapabilities {
    // `raw && typeof raw === "object"` : un tableau y passe aussi, sans aucun champ.
    let Some(value) = raw.filter(|raw| matches!(raw, JsValue::Object(_) | JsValue::Array(_))) else {
        return no_capabilities();
    };
    let is_true = |key| value.field(key).and_then(JsValue::as_bool) == Some(true);
    let light_downloads = is_true("lightDownloads");
    // Absent : suit l'Allégé ; présent : `true` seulement.
    let follows_light = |key| {
        if value.field(key).is_some() {
            is_true(key)
        } else {
            light_downloads
        }
    };
    let announced = value
        .field("lightPresets")
        .and_then(JsValue::as_array)
        .map(|presets| presets.iter().filter_map(JsValue::as_str).map(str::to_owned).collect());
    // Un serveur ancien n'annonce rien : les trois paliers historiques, et
    // seulement s'il autorise l'Allégé. Un serveur récent dit lui-même ce
    // qu'il sert — `pmax` seul est un cas normal.
    let defaults = || {
        let presets = if light_downloads {
            DEFAULT_LIGHT_PRESETS.as_slice()
        } else {
            &[]
        };
        presets.iter().map(|preset| (*preset).to_owned()).collect()
    };
    OfflineDownloadCapabilities {
        downloads: is_true("downloads"),
        remux_downloads: follows_light("remuxDownloads"),
        light_downloads,
        audio_conversion: follows_light("audioConversion"),
        light_presets: announced.unwrap_or_else(defaults),
    }
}
