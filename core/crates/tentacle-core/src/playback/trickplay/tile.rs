//! La TUILE d'une position : quelle planche de vignettes, et où dedans.
//!
//! Portage à l'identique de `getTrickplayTile` et `getTrickplayTileCount`
//! (`utils/trickplay.ts`, shared). Les nombres restent des `f64` : un
//! intervalle nul rend `Infinity` ou `NaN`, comme en JavaScript.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Une entrée du manifeste trickplay (Jellyfin 10.9+), pour une largeur.
/// ⚠️ Champs de Jellyfin : ils ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct PlaybackTrickplayInfo {
    pub width: f64,
    pub height: f64,
    pub tile_width: f64,
    pub tile_height: f64,
    pub thumbnail_count: f64,
    /// L'écart entre deux vignettes, en millisecondes.
    pub interval: f64,
    /// Débit approché des planches, en bits/s — aucune règle ne le lit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bandwidth: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrickplayTileCoords {
    /// Le rang de la planche (JPEG) à charger, à partir de 0.
    pub tile_index: f64,
    /// Décalage horizontal dans la planche, en pixels.
    pub x_in_tile: f64,
    /// Décalage vertical dans la planche, en pixels.
    pub y_in_tile: f64,
}

/// `Math.max(a, b)` : un NaN l'emporte, là où `f64::max` l'ignorerait.
pub(super) fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// `Math.min(a, b)`.
pub(super) fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// D'une position de lecture (ms) à la planche et au décalage à y montrer.
pub fn get_trickplay_tile(position_ms: f64, info: &PlaybackTrickplayInfo) -> TrickplayTileCoords {
    let tiles_per_image = info.tile_width * info.tile_height;
    let safe_position = js_max(0.0, position_ms);
    let frame_index = (safe_position / info.interval).floor();
    let tile_index = (frame_index / tiles_per_image).floor();
    // `%` de JavaScript et de Rust : le reste du signe du dividende.
    let local_index = frame_index % tiles_per_image;
    TrickplayTileCoords {
        tile_index,
        x_in_tile: (local_index % info.tile_width) * info.width,
        y_in_tile: (local_index / info.tile_width).floor() * info.height,
    }
}

/// Le nombre de planches d'une largeur.
pub fn get_trickplay_tile_count(info: &PlaybackTrickplayInfo) -> f64 {
    let tiles_per_image = info.tile_width * info.tile_height;
    (info.thumbnail_count / tiles_per_image).ceil()
}
