//! Après une TERMINAISON en pleine lecture, où rouvrir l'app — Apple TV et
//! Android TV, une seule règle.
//!
//! Portage à l'identique de `playback/coldStart.ts` (tv-core). Le lecteur
//! tient un marqueur PERSISTANT (`PLAYBACK_MARKER_KEY`) : posé à son
//! ouverture (`playing`), passé à `background` quand l'app est quittée, rendu
//! à `playing` à son retour, rafraîchi tant qu'il vit, retiré quand on quitte
//! le lecteur. Au démarrage suivant, sa présence dit qu'une lecture a été
//! interrompue par la mort de l'app :
//! - on rouvre la FICHE de ce qui était lu, « Reprendre » à la position
//!   notée : celle du film, celle de la SÉRIE pour un épisode. JAMAIS le
//!   lecteur : un titre qui pose problème ferait replanter l'app en boucle ;
//! - au-delà de `COLD_START_FRESH_MS`, pour un autre compte ou un autre
//!   appareil, ou sans marqueur (on avait quitté le lecteur) : l'accueil.
//!
//! Le stockage reste à l'hôte : il donne ce que rend `getItem`, et écrit ce
//! que rend `playback_marker_json`. Le marqueur est une donnée du COMPTE : le
//! déjumelage le purge.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::items::TrackingItem;
use super::js_json;

/// Clé de stockage — un nom traversé par une chaîne : ne jamais la renommer.
pub const PLAYBACK_MARKER_KEY: &str = "tentacle_playback_marker";
/// Au-delà, rouvrir une lecture surprendrait plus qu'elle n'aiderait.
pub const COLD_START_FRESH_MS: f64 = 3.0 * 3_600_000.0;
/// Une marque venue du futur (horloge reculée) ne prouve rien.
const CLOCK_SLACK_MS: f64 = 60_000.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackOwner {
    pub user_id: String,
    pub device_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum PlaybackMarkerPhase {
    Playing,
    Background,
}

/// Le marqueur d'une lecture en cours. ⚠️ Ces noms sont ceux du stockage de
/// l'appareil ; l'ordre des champs est celui où le lecteur les écrit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackMarker {
    pub item_id: String,
    pub owner: PlaybackOwner,
    pub phase: PlaybackMarkerPhase,
    /// Dernière nouvelle du lecteur (ms).
    #[serde(with = "js_json::number")]
    #[ts(type = "number")]
    pub at: f64,
    /// L'instance de lecteur qui l'a écrit : un lecteur ne retire que le sien
    /// (l'épisode suivant monte avant que le précédent ne parte).
    pub player_id: String,
    /// La série d'un épisode : sa fiche est celle de la relance, même sans réseau.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub series_id: Option<String>,
    /// La position à la dernière écriture (s) — exacte au passage en
    /// arrière-plan. Jellyfin 12.1 accuse parfois un arrêt sans l'écrire : à
    /// la relance, elle l'emporte sur une reprise relue plus ancienne.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "js_json::optional_number")]
    #[ts(optional, type = "number")]
    pub position_seconds: Option<f64>,
}

/// La fiche de ce qui était lu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColdStartDetail {
    pub item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub series_id: Option<String>,
}

/// Où atterrir : l'accueil, ou la fiche de `itemId` (ce qui était lu).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[ts(export)]
pub enum ColdStartLanding {
    Home,
    Detail(ColdStartDetail),
}

pub fn cold_start_landing(
    marker: Option<&PlaybackMarker>,
    now_ms: f64,
    owner: Option<&PlaybackOwner>,
) -> ColdStartLanding {
    let (Some(marker), Some(owner)) = (marker, owner) else {
        return ColdStartLanding::Home;
    };
    if marker.owner.user_id != owner.user_id || marker.owner.device_id != owner.device_id {
        return ColdStartLanding::Home;
    }
    if now_ms - marker.at > COLD_START_FRESH_MS || marker.at - now_ms > CLOCK_SLACK_MS {
        return ColdStartLanding::Home;
    }
    ColdStartLanding::Detail(ColdStartDetail {
        item_id: marker.item_id.clone(),
        // `marker.seriesId ? … : …` : une série vide n'en est pas une.
        series_id: marker.series_id.clone().filter(|series| !series.is_empty()),
    })
}

/// La fiche à ouvrir : celle du film, celle de la SÉRIE pour un épisode.
/// L'item relu fait foi ; sans lui (serveur muet), la série que le marqueur a
/// notée.
pub fn cold_start_detail_id(landing: &ColdStartDetail, item: Option<&TrackingItem>) -> String {
    match item {
        Some(item) => {
            let series = item.series_id.as_deref().filter(|series| !series.is_empty());
            match series {
                Some(series) if item.is_kind("Episode") => series.to_owned(),
                _ => landing.item_id.clone(),
            }
        }
        None => landing.series_id.clone().unwrap_or_else(|| landing.item_id.clone()),
    }
}

/// Relit le marqueur — `raw` : ce que rend `getItem(PLAYBACK_MARKER_KEY)`.
/// `None` : absent, illisible, ou incomplet. Les mêmes exigences que le
/// TypeScript (`isMarker`) : une série ou une position présentes mais du
/// mauvais genre (`null` compris) rendent le marqueur illisible.
pub fn read_playback_marker(raw: Option<&str>) -> Option<PlaybackMarker> {
    let value: Value = serde_json::from_str(raw.unwrap_or("null")).ok()?;
    let marker = value.as_object()?;
    let text = |object: &serde_json::Map<String, Value>, key: &str| -> Option<String> {
        object.get(key).and_then(Value::as_str).map(str::to_owned)
    };
    let item_id = text(marker, "itemId")?;
    let at = marker.get("at").and_then(Value::as_f64)?;
    let player_id = text(marker, "playerId")?;
    let position_seconds = match marker.get("positionSeconds") {
        None => None,
        Some(position) => Some(position.as_f64().filter(|seconds| seconds.is_finite())?),
    };
    let series_id = match marker.get("seriesId") {
        None => None,
        Some(series) => Some(series.as_str()?.to_owned()),
    };
    let phase = match marker.get("phase").and_then(Value::as_str)? {
        "playing" => PlaybackMarkerPhase::Playing,
        "background" => PlaybackMarkerPhase::Background,
        _ => return None,
    };
    let owner = marker.get("owner").and_then(Value::as_object)?;
    Some(PlaybackMarker {
        item_id,
        owner: PlaybackOwner {
            user_id: text(owner, "userId")?,
            device_id: text(owner, "deviceId")?,
        },
        phase,
        at,
        player_id,
        series_id,
        position_seconds,
    })
}

/// Ce que `writePlaybackMarker` écrit sous `PLAYBACK_MARKER_KEY`.
pub fn playback_marker_json(marker: &PlaybackMarker) -> String {
    serde_json::to_string(marker).unwrap_or_default()
}

/// Faut-il retirer le marqueur ? Toujours sans `player_id` ; sinon seulement
/// si c'est le sien (`clearPlaybackMarker`).
pub fn should_clear_playback_marker(raw: Option<&str>, player_id: Option<&str>) -> bool {
    match player_id {
        None => true,
        Some(player_id) => read_playback_marker(raw).is_some_and(|marker| marker.player_id == player_id),
    }
}
