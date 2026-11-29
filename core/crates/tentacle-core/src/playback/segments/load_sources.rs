//! Les sources BRUTES des passages, telles que Jellyfin et ses greffons les
//! rendent, mises dans la forme que le résolveur lit.
//!
//! Ce que fait `fetchBundle` (`apps/backend/src/services/jellyfinSegments.ts`)
//! de ses réponses, sans le réseau. Le serveur passait le JSON tel quel au
//! résolveur ; ici chaque source est LUE — avec la même tolérance : une
//! entrée étrangère (un nombre là où on attend des bornes, un passage sans
//! type) est écartée seule, jamais la source entière.

use serde_json::Value;

use super::chapters::ChapterMarker;
use super::plugins::{IntroSkipperBounds, IntroSkipperDictPayload, IntroSkipperTimestampsPayload};
use super::resolve::MediaSegmentsPayload;
use super::types::TICKS_PER_MS;
use crate::playback::js_number::js_round;

fn items_of(raw: Option<&Value>) -> Option<&Vec<Value>> {
    raw?.get("Items")?.as_array()
}

/// L'API native a-t-elle dit quelque chose ? Alors le greffon n'est pas consulté.
pub(super) fn has_native_segments(raw: Option<&Value>) -> bool {
    items_of(raw).is_some_and(|items| !items.is_empty())
}

/// La réponse de `GET /MediaSegments/{id}`. Un élément illisible reste un
/// élément (sans type : le résolveur le saute) — des `Items` présents font
/// foi, même si aucun ne dit rien.
pub(super) fn media_segments(raw: Option<&Value>) -> Option<MediaSegmentsPayload> {
    let items = items_of(raw)?;
    Some(MediaSegmentsPayload {
        items: Some(
            items
                .iter()
                .map(|item| serde_json::from_value(item.clone()).unwrap_or_default())
                .collect(),
        ),
    })
}

fn bounds_of(raw: &Value) -> Option<IntroSkipperBounds> {
    serde_json::from_value(raw.clone()).ok()
}

/// Le dictionnaire du greffon (`/Episode/{id}/IntroSkipperSegments`).
pub(super) fn plugin_dict(raw: Option<&Value>) -> Option<IntroSkipperDictPayload> {
    let entries = raw?.as_object()?;
    Some(
        entries
            .iter()
            .map(|(key, value)| (key.clone(), bounds_of(value)))
            .collect(),
    )
}

/// Une valeur du dictionnaire porte-t-elle une fin exploitable ? Sinon les
/// propriétés nommées sont demandées.
pub(super) fn dict_usable(dict: &IntroSkipperDictPayload) -> bool {
    dict.values().flatten().any(|bounds| bounds.end_seconds() > 0.0)
}

/// Les propriétés nommées du greffon (`/Episode/{id}/Timestamps`).
pub(super) fn plugin_timestamps(raw: Option<&Value>) -> Option<IntroSkipperTimestampsPayload> {
    let fields = raw?.as_object()?;
    let bounds = |name: &str| fields.get(name).and_then(bounds_of);
    Some(IntroSkipperTimestampsPayload {
        introduction: bounds("introduction"),
        credits: bounds("credits"),
        recap: bounds("recap"),
        preview: bounds("preview"),
        commercial: bounds("commercial"),
    })
}

/// Le greffon ne connaît que les épisodes.
pub(super) fn is_episode(item: Option<&Value>) -> bool {
    item.and_then(|item| item.get("Type")).and_then(Value::as_str) == Some("Episode")
}

/// Les chapitres NOMMÉS du titre (un nom, un début) ; `None` s'il n'en dit rien.
pub(super) fn chapter_markers(item: Option<&Value>) -> Option<Vec<ChapterMarker>> {
    let chapters = item?.get("Chapters")?.as_array()?;
    Some(
        chapters
            .iter()
            .filter_map(|chapter| {
                Some(ChapterMarker {
                    start_position_ticks: chapter.get("StartPositionTicks")?.as_f64()?,
                    name: Some(chapter.get("Name")?.as_str()?.to_owned()),
                })
            })
            .collect(),
    )
}

/// La durée du titre en millisecondes ; 0 quand il n'a pas pu être lu. ⚠️ Le
/// résolveur la lit pour dire s'il reste quelque chose après le générique.
pub(super) fn runtime_ms(item: Option<&Value>) -> f64 {
    let ticks = item
        .and_then(|item| item.get("RunTimeTicks"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if ticks > 0.0 {
        js_round(ticks / TICKS_PER_MS)
    } else {
        0.0
    }
}

/// La bibliothèque RACINE du titre — l'ancêtre `CollectionFolder`. Aucune
/// heuristique de chemin : c'est Jellyfin qui le dit.
pub(super) fn collection_folder_id(ancestors: Option<&Value>) -> Option<String> {
    ancestors?.as_array()?.iter().find_map(|entry| {
        let is_library = entry.get("Type").and_then(Value::as_str) == Some("CollectionFolder");
        entry
            .get("Id")
            .and_then(Value::as_str)
            .filter(|_| is_library)
            .map(str::to_owned)
    })
}
