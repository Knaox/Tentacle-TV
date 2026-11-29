//! Ce que le lecteur DÉCLARE au serveur (`playback:declare`, capacité
//! `sessions.musicControl`) pour paraître dans les sessions en cours de
//! l'administration, et quand il le redit — `octave/declaredPlayback.ts`.
//!
//! - Un titre de la BIBLIOTHÈQUE porte son élément Jellyfin : sa session existe
//!   déjà chez Jellyfin, la déclaration y donne la position à la seconde.
//! - Un titre d'EXTENSION n'a pas d'élément : la déclaration EST sa session,
//!   générique, sans le nom de l'extension.
//! - Rien ne joue (arrêt, fin de file, erreur) : `None`.
//!
//! La forme déclarée (`DeclaredPlaybackDto`) traverse le réseau : gelée.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::js;
use super::track::Track;
use crate::text::{is_js_whitespace, js_trim};

/// Un battement, même sans changement : la position du tableau de bord se recale.
pub const DECLARE_HEARTBEAT_MS: f64 = 15_000.0;
/// Au-delà de cet écart à la position attendue, on redit tout de suite.
pub const DECLARE_DRIFT_MS: f64 = 2_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct DeclaredPlayback {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub item_id: Option<String>,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub artists: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub album: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub duration_ms: Option<Value>,
    pub position_ms: i64,
    pub is_paused: bool,
}

/// Une pochette que le tableau de bord peut afficher : un chemin du serveur
/// Tentacle (`/api/…`, sans « .. ») ou du https public.
fn displayable_artwork(url: Option<&str>) -> Option<&str> {
    let url = url?;
    let spaceless = |text: &str| !text.chars().any(is_js_whitespace);
    if url.starts_with("/api/") && spaceless(url) && !url.contains("..") {
        return Some(url);
    }
    let rest = url
        .get(..8)
        .filter(|scheme| scheme.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])?;
    let (host, path) = rest.split_once('/')?;
    (!host.is_empty() && spaceless(host) && spaceless(path)).then_some(url)
}

fn non_empty(text: Option<&str>) -> Option<String> {
    let trimmed = js_trim(text?);
    (!trimmed.is_empty()).then(|| js::utf16_prefix(trimmed, 300).to_owned())
}

/// `artists.map((a) => a.name).join(", ")` : un nom absent compte pour vide.
fn artist_names(track: &Track) -> Option<String> {
    let names: Vec<String> = track
        .field("artists")?
        .as_array()?
        .iter()
        .map(|artist| match artist.get("name") {
            Some(Value::String(name)) => name.clone(),
            Some(Value::Null) | None => String::new(),
            Some(other) => other.to_string(),
        })
        .collect();
    Some(names.join(", "))
}

/// L'écoute à déclarer pour cet état du lecteur, ou `None` si rien ne joue.
/// `phase` : la phase du lecteur ; `position_ms` et les deux durées : ce que
/// la barre montre (`PositionState`, `PlayerSnapshot.durationMs`).
pub fn declared_playback_of(
    track: Option<&Track>,
    phase: &str,
    position_ms: f64,
    position_duration: Option<&Value>,
    snapshot_duration: Option<&Value>,
) -> Option<DeclaredPlayback> {
    let track = track?;
    if matches!(phase, "idle" | "ended" | "error") {
        return None;
    }
    let title = non_empty(track.text("title"))?;
    let item_id = (track.text("availability") == Some("library") && track.truthy("jellyfinId"))
        .then(|| track.text("jellyfinId").map(str::to_owned))
        .flatten();
    let duration = js::present(position_duration)
        .or(js::present(snapshot_duration))
        .or(track.field("durationMs"))
        .filter(|duration| duration.as_f64().is_some_and(|ms| ms > 0.0));
    // La pochette d'un titre de la bibliothèque, le serveur la tient de Jellyfin.
    let image_url = if item_id.is_none() {
        displayable_artwork(track.text("artworkUrl")).map(str::to_owned)
    } else {
        None
    };
    Some(DeclaredPlayback {
        key: js::utf16_prefix(track.key(), 512).to_owned(),
        item_id,
        title,
        artists: non_empty(artist_names(track).as_deref()),
        album: non_empty(track.field("album").and_then(|album| js::text(album.get("title")))),
        image_url,
        duration_ms: duration.cloned(),
        position_ms: position_ms.floor().max(0.0) as i64,
        // Le son n'avance qu'en lecture : une source qui charge n'est pas « en cours ».
        is_paused: phase != "playing",
    })
}

/// Ce qui a été déclaré en dernier, et quand.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct LastDeclared {
    pub state: Option<DeclaredPlayback>,
    pub at: f64,
}

/// Faut-il redire l'écoute maintenant ? Un changement d'état, un saut, ou le battement.
pub fn should_redeclare(last: Option<&LastDeclared>, next: Option<&DeclaredPlayback>, now: f64) -> bool {
    let Some(last) = last else {
        return next.is_some();
    };
    let (Some(prev), Some(next)) = (&last.state, next) else {
        return last.state.is_some() != next.is_some();
    };
    let same_duration = match (&prev.duration_ms, &next.duration_ms) {
        (Some(a), Some(b)) => a.as_f64() == b.as_f64(),
        (None, None) => true,
        _ => false,
    };
    if prev.key != next.key || prev.is_paused != next.is_paused || !same_duration {
        return true;
    }
    if now - last.at >= DECLARE_HEARTBEAT_MS {
        return true;
    }
    let expected = if prev.is_paused {
        prev.position_ms as f64
    } else {
        prev.position_ms as f64 + (now - last.at)
    };
    (next.position_ms as f64 - expected).abs() > DECLARE_DRIFT_MS
}

#[cfg(test)]
#[path = "declared_tests.rs"]
mod tests;
