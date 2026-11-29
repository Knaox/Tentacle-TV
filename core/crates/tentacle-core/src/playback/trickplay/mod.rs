//! Les VIGNETTES (trickplay) : la tuile d'une position, la largeur à prendre,
//! la vignette d'une reprise, l'URL d'une planche.
//!
//! Portage à l'identique de `utils/trickplay.ts` (shared) et de
//! `jellyfin/trickplayUrl.ts` (api-client), prouvé par les cas communs
//! `core/parity/playback/trickplay.*.cases.json`.

mod js_object;
mod js_string_number;
mod selection;
mod tile;
mod url;

pub use js_object::JsObject;
pub use js_string_number::js_string_to_number;
pub use selection::{
    TrickplayManifest, TrickplayResumeSprite, TrickplaySelection, pick_best_trickplay_width, resolve_resume_sprite,
};
pub use tile::{PlaybackTrickplayInfo, TrickplayTileCoords, get_trickplay_tile, get_trickplay_tile_count};
pub use url::build_trickplay_tile_url;

#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
