//! En direct : la source de lecture d'un titre, et le rapport d'écoute.

use serde_json::{Value, json};

use super::direct::{Direct, INVALID, NOT_FOUND, TRACK_FIELDS};
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::octave::library::is_jellyfin_id;
use crate::octave::library::mapping::row_from_item;

/// La source de lecture d'un titre (`PlaybackSource`) : le fichier lui-même,
/// jamais transcodé. L'adresse ne porte aucun secret : le moteur y pose
/// l'authentification.
pub(super) async fn source(direct: &Direct, id: &str) -> Result<Value, Refusal> {
    let item = direct.item(id, TRACK_FIELDS).await?;
    let row = row_from_item(&item)
        .filter(|row| row.kind == "track")
        .ok_or(NOT_FOUND)?;
    let gain = row
        .normalization_gain
        .as_ref()
        .map(|gain| json!({ "trackGainDb": gain, "trackPeak": null, "albumGainDb": null, "albumPeak": null }));
    Ok(json!({
        "trackKey": format!("jf:{}", row.id),
        "url": format!("/Audio/{}/stream?static=true", row.id),
        "origin": "library",
        "complete": true,
        "sizeBytes": row.size_bytes,
        "durationMs": row.duration_ms,
        "format": row.format,
        "replayGain": gain,
        "expiresAt": null,
    }))
}

/// Le rapport d'écoute à Jellyfin, au nom de l'appareil qui écoute
/// (`media/playbackReport.ts`) : c'est Jellyfin qui compte l'écoute à l'arrêt.
pub(super) async fn playback(direct: &Direct, item_id: &str, position_ms: f64, event: &str) -> Result<Value, Refusal> {
    if !is_jellyfin_id(item_id) || !position_ms.is_finite() || position_ms < 0.0 {
        return Err(INVALID);
    }
    let path = match event {
        "start" => "/Sessions/Playing",
        "progress" | "pause" => "/Sessions/Playing/Progress",
        "stop" => "/Sessions/Playing/Stopped",
        _ => return Err(INVALID),
    };
    let mut body = json!({
        "ItemId": item_id,
        "MediaSourceId": item_id,
        "PositionTicks": position_ms.floor() as i64 * 10_000,
        "PlayMethod": "DirectPlay",
        "CanSeek": true,
    });
    match event {
        "start" => body["IsPaused"] = Value::Bool(false),
        "stop" => {}
        _ => {
            body["IsPaused"] = Value::Bool(event == "pause");
            body["EventName"] = Value::from(if event == "pause" { "Pause" } else { "TimeUpdate" });
        }
    }
    let sent = direct
        .jellyfin
        .execute(JellyfinRequest::post(path).json(&body).telemetry())
        .await;
    Ok(json!({ "ok": sent.is_ok() }))
}
