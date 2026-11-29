//! QUELLE largeur prendre dans un manifeste, et la vignette EXACTE d'une
//! position de reprise.
//!
//! Portage à l'identique de `pickBestTrickplayWidth` et `resolveResumeSprite`
//! (`utils/trickplay.ts`, shared). Géométrie seule, sans URL : la carte en
//! ligne la complète avec l'URL du proxy, la carte hors ligne avec le fichier
//! local. C'est la MÊME math que l'aperçu de la barre de progression : la
//! position venant de `UserData`, tous les appareils calculent la même case.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_object::JsObject;
use super::js_string_number::js_string_to_number;
use super::tile::{PlaybackTrickplayInfo, get_trickplay_tile, js_max, js_min};
use crate::playback::js_number::js_number_string;

/// Le manifeste : source (`mediaSourceId`) → largeur (en texte) → entrée.
/// L'ordre des clés est celui de JavaScript (`JsObject`). Une `struct` à un
/// champ : serde l'écrit et la lit comme son contenu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, as = "BTreeMap<String, BTreeMap<String, PlaybackTrickplayInfo>>")]
pub struct TrickplayManifest(pub JsObject<JsObject<PlaybackTrickplayInfo>>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrickplaySelection {
    pub media_source_id: String,
    pub width: f64,
    pub info: PlaybackTrickplayInfo,
}

/// La largeur visée quand l'appelant n'en donne pas.
const PREFERRED_WIDTH: f64 = 320.0;

/// Jellyfin compte en ticks de 100 ns.
const TICKS_PER_MS: f64 = 10_000.0;

/// La meilleure entrée d'un manifeste : la source demandée (sinon la
/// première), puis la largeur la plus proche de `preferred` (320 par défaut).
/// `None` : manifeste absent, vide, ou sans largeur lisible.
pub fn pick_best_trickplay_width(
    manifest: Option<&TrickplayManifest>,
    media_source_id: Option<&str>,
    preferred: Option<f64>,
) -> Option<TrickplaySelection> {
    let sources = &manifest?.0;
    let source_ids = sources.keys();
    let first = *source_ids.first()?;
    let preferred = preferred.unwrap_or(PREFERRED_WIDTH);

    let source_id = media_source_id
        .filter(|id| !id.is_empty() && sources.get(id).is_some())
        .unwrap_or(first);
    let widths_of_source = sources.get(source_id)?;

    let mut widths = widths_of_source
        .keys()
        .into_iter()
        .map(js_string_to_number)
        .filter(|width| width.is_finite() && *width > 0.0);
    // `reduce` sans valeur de départ : à distance égale, la première garde.
    let start = widths.next()?;
    let best = widths.fold(start, |kept, width| {
        if (width - preferred).abs() < (kept - preferred).abs() {
            width
        } else {
            kept
        }
    });
    // Relue par `String(best)` : une clé « 320.0 » ou « 0x140 » ne se retrouve pas.
    let info = widths_of_source.get(&js_number_string(best))?;

    Some(TrickplaySelection {
        media_source_id: source_id.to_owned(),
        width: best,
        info: *info,
    })
}

/// La vignette d'une reprise : sa planche, sa colonne et sa rangée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrickplayResumeSprite {
    pub selection: TrickplaySelection,
    pub tile_index: f64,
    /// Colonne et rangée de la vignette dans sa planche (indices entiers).
    pub col: f64,
    pub row: f64,
}

/// La vignette EXACTE d'une position de reprise : quelle planche, quelle case.
pub fn resolve_resume_sprite(
    manifest: Option<&TrickplayManifest>,
    position_ticks: f64,
    media_source_id: Option<&str>,
) -> Option<TrickplayResumeSprite> {
    if position_ticks <= 0.0 {
        return None;
    }
    let selection = pick_best_trickplay_width(Some(manifest?), media_source_id, None)?;
    let info = selection.info;
    if info.interval <= 0.0 || info.width <= 0.0 || info.height <= 0.0 {
        return None;
    }
    // La position peut dépasser la dernière vignette (fin de fichier, durée
    // arrondie) : bornée, sinon l'index viserait une planche qui n'existe pas.
    let position_ms = js_min(
        position_ticks / TICKS_PER_MS,
        js_max(0.0, (info.thumbnail_count - 1.0) * info.interval),
    );
    let coords = get_trickplay_tile(position_ms, &info);
    Some(TrickplayResumeSprite {
        selection,
        tile_index: coords.tile_index,
        col: coords.x_in_tile / info.width,
        row: coords.y_in_tile / info.height,
    })
}
