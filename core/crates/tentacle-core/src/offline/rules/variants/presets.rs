//! Presets du mode Allégé — MIROIR de `apps/backend/src/routes/downloads.ts`
//! (le backend reste l'autorité : un preset inconnu y est refusé).
//!
//! Portage à l'identique de `core/presets.ts` (offline-core). L'estimation de
//! taille sert au contrôle d'espace et à l'affichage du dialogue : durée ×
//! (débit vidéo + audio) × 1,15 de marge.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::js_number::{js_round, js_truthy};

/// Un preset de l'Allégé. ⚠️ `id` traverse (routes du serveur, colonne `files.preset`) : il ne se renomme pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineLightPreset {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    pub max_height: f64,
    pub video_bit_rate: f64,
    pub audio_bit_rate: f64,
}

const fn preset(id: &'static str, max_height: f64, video_bit_rate: f64, audio_bit_rate: f64) -> OfflineLightPreset {
    OfflineLightPreset {
        id,
        max_height,
        video_bit_rate,
        audio_bit_rate,
    }
}

pub const LIGHT_PRESETS: [OfflineLightPreset; 3] = [
    preset("p1080", 1080.0, 8_000_000.0, 192_000.0),
    preset("p720", 720.0, 4_000_000.0, 160_000.0),
    preset("p480", 480.0, 1_500_000.0, 128_000.0),
];

const TICKS_PER_SECOND: f64 = 10_000_000.0;
const ESTIMATE_MARGIN: f64 = 1.15;

/// La taille estimée d'un Allégé ; `None` sans durée, ou pour un preset inconnu.
pub fn estimate_light_size_bytes(runtime_ticks: Option<f64>, preset_id: &str) -> Option<f64> {
    let runtime_ticks = runtime_ticks.filter(|ticks| js_truthy(*ticks) && *ticks > 0.0)?;
    let preset = LIGHT_PRESETS.iter().find(|preset| preset.id == preset_id)?;
    let seconds = runtime_ticks / TICKS_PER_SECOND;
    let bytes_per_second = (preset.video_bit_rate + preset.audio_bit_rate) / 8.0;
    Some(js_round(seconds * bytes_per_second * ESTIMATE_MARGIN))
}
