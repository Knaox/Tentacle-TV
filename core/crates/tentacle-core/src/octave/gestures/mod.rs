//! LES GESTES D'OCTAVE sur un titre, une playlist, un album, un artiste — `octave/actions/` et `octave/playlists/`
//! d'api-client, composés ici d'un seul appel : aimer, ajouter à une playlist, en créer une, la dupliquer, la supprimer,
//! poser un favori de la bibliothèque.
//!
//! - L'EFFET D'ABORD : le cœur se remplit, la rangée entre ou part de la liste ouverte avant que le serveur ait répondu ;
//!   un refus rend l'image d'avant.
//! - Un titre de la BIBLIOTHÈQUE va à Jellyfin ; un titre d'ailleurs, à l'extension de musique, qui l'ajoute à la
//!   bibliothèque : il y faut le droit, et qu'il reste des ajouts aujourd'hui (`acquire`).
//! - Un refus se dit par sa raison (liste fermée du contrat) : l'écran a ses mots.

pub mod acquire;
pub mod add;
pub mod chooser;
pub mod entering;
pub mod like;
pub mod manage;
pub mod shelf;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::octave::extension::{MusicProvider, music_extension};
use crate::octave::track::TrackRef;

/// Pourquoi un geste n'a pas abouti.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveGestureRefusal")]
pub struct GestureRefusal {
    /// « quota », « forbidden », « unavailable », « notFound », « failed ».
    pub reason: String,
    /// La limite du jour, quand c'est elle (`reason: "quota"`).
    pub daily_limit: Option<i32>,
}

/// Ce qu'un geste a fait.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveGestureTold")]
pub struct GestureTold {
    pub done: bool,
    /// Un titre d'ailleurs : il attend d'entrer dans la bibliothèque.
    pub pending: bool,
    /// Combien d'ajouts restent aujourd'hui, à dire quand on approche de la limite ; `null` : rien à dire.
    pub left: Option<i32>,
    pub refusal: Option<GestureRefusal>,
}

/// Ce que ce compte peut faire d'un titre hors bibliothèque ; un titre de la bibliothèque s'aime et s'ajoute toujours.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveTrackGestures")]
pub struct TrackGestures {
    /// L'extension dont les titres se prennent ; `null` : aucune.
    pub plugin_id: Option<String>,
    pub like: bool,
    /// Retirer un cœur, même sans le droit d'ajouter.
    pub unlike: bool,
    pub add_to_playlist: bool,
}

/// Un titre de la bibliothèque, et son élément Jellyfin.
fn library_id(track: &TrackRef) -> Option<&str> {
    (track.text("availability") == Some("library"))
        .then(|| track.text("jellyfinId"))
        .flatten()
}

/// Un titre de CETTE extension, et son identifiant chez elle.
fn outside_id<'a>(provider: &MusicProvider, track: &'a TrackRef) -> Option<&'a str> {
    let external = track.field("external")?;
    (external["pluginId"].as_str() == Some(provider.plugin_id.as_str()))
        .then(|| external["id"].as_str())
        .flatten()
}

pub async fn track_gestures(context: &CoreContext) -> TrackGestures {
    let Some(provider) = music_extension(context).await else {
        return TrackGestures::default();
    };
    let acquire = acquire::rights(context, &provider).await.acquire;
    TrackGestures {
        like: acquire && provider.route("like").is_some(),
        unlike: provider.route("like").is_some(),
        add_to_playlist: acquire && provider.route("playlistAdd").is_some(),
        plugin_id: Some(provider.plugin_id),
    }
}

/// La raison d'un refus rendu par l'extension (`ExternalActionOutcome`).
fn reason_of(outcome: &Value) -> &str {
    outcome["reason"].as_str().unwrap_or("failed")
}
