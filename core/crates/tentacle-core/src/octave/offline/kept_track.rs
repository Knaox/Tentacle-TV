//! Le titre relu de sa fiche gardée (`deviceModel.ts` › `keptToTrack`) et la
//! source d'une copie gardée (`keptSources.ts` › `keptSource`) : un titre gardé
//! sur cet appareil se lit depuis le disque, en ligne comme hors ligne.

use serde_json::{Value, json};

use super::kept::KeptMusicTrack;
use crate::octave::track::Track;

/// La route de lecture d'un titre de la bibliothèque (`MUSIC_ROUTES.stream`).
const MUSIC_STREAM_ROUTE: &str = "/api/music/stream/:id";

/// Le titre tel que l'interface le montrait ; une fiche illisible se refait
/// des colonnes gardées. `local_cover` : l'adresse locale de sa pochette, si
/// elle est sur le disque.
pub fn kept_to_track(kept: &KeptMusicTrack, local_cover: Option<&str>) -> Track {
    let parsed = serde_json::from_str::<Value>(&kept.track_json)
        .ok()
        .and_then(|value| match value {
            Value::Object(map) if map.get("key").and_then(Value::as_str) == Some(kept.track_key.as_str()) => {
                Some(Track(map))
            }
            _ => None,
        });
    let library = kept.origin == "library";
    let named = |name: &Option<String>| name.as_deref().filter(|name| !name.is_empty()).map(str::to_owned);
    let base = parsed.unwrap_or_else(|| {
        let value = json!({
            "key": kept.track_key,
            "jellyfinId": if library { Some(kept.item_id.as_str()) } else { None },
            "external": null,
            "title": kept.title,
            "artists": named(&kept.artist).map_or_else(Vec::new, |name| vec![json!({ "name": name, "mbid": null, "jellyfinId": null })]),
            "album": named(&kept.album).map(|title| json!({ "title": title, "mbid": null, "jellyfinId": null })),
            "durationMs": kept.duration_ms,
            "trackNumber": kept.track_number,
            "discNumber": kept.disc_number,
            "year": null,
            "artworkUrl": null,
            "mbids": { "recording": null, "release": null, "releaseGroup": null, "artists": [] },
            "availability": if library { "library" } else { "cache" },
            "format": null,
            "favorite": false,
        });
        match value {
            Value::Object(map) => Track(map),
            _ => Track(serde_json::Map::new()),
        }
    });
    match local_cover.filter(|local| !local.is_empty() && kept.cover_rel.as_deref().is_some_and(|rel| !rel.is_empty()))
    {
        Some(local) => base.with([("artworkUrl".to_owned(), Value::from(local))]),
        None => base,
    }
}

/// La source de la copie GARDÉE (`PlaybackSource`) : elle se lit depuis le
/// disque ; `url` — le serveur — n'est repris que si elle manque.
pub fn kept_source(kept: &KeptMusicTrack, user_id: &str, local_uri: Option<&str>) -> Value {
    let library = kept.origin == "library";
    let fallback = if library {
        MUSIC_STREAM_ROUTE.replacen(":id", &kept.item_id, 1)
    } else {
        kept.source_path.clone().unwrap_or_default()
    };
    let mut kept_field = json!({ "userId": user_id });
    if let Some(uri) = local_uri {
        kept_field["localUri"] = Value::from(uri);
    }
    json!({
        "trackKey": kept.track_key,
        "url": fallback,
        "origin": if library { "library" } else { "plugin" },
        "complete": true,
        "sizeBytes": kept.expected_size,
        "durationMs": kept.duration_ms,
        "format": null,
        "replayGain": null,
        "expiresAt": null,
        "kept": kept_field,
    })
}
