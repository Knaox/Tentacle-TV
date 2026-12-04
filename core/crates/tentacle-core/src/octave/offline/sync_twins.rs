//! La version BIBLIOTHÈQUE d'un titre d'ailleurs gardé, lue dans la playlist elle-même (vague 4K) :
//! une playlist gardée tenait un titre de l'extension (`ext:…`) ; relue, elle ne le cite plus mais
//! porte un titre de la bibliothèque qui est le MÊME morceau (la règle « même morceau » du moteur,
//! `twins::same_recording_of`) — l'extension l'a fait entrer dans la bibliothèque. Ce titre est son
//! jumeau : la tenue à jour garde la version d'aujourd'hui PUIS retire l'ancienne copie, jamais
//! l'inverse (`sync_plan`, règle 2). L'évènement `music:resolved` dit la même chose en direct ; cette
//! lecture vaut pour ce qui s'est passé application fermée.

use std::collections::HashMap;

use super::kept::{KeptMusicCollection, KeptMusicTrack};
use super::kept_track::kept_to_track;
use crate::octave::track::TrackRef;
use crate::octave::twins::{TwinTrack, same_recording_of};

fn twin(track: &crate::octave::track::Track) -> TwinTrack {
    serde_json::from_value(serde_json::Value::Object(track.0.clone())).unwrap_or_default()
}

fn is_library(track: &TrackRef) -> bool {
    track.truthy("jellyfinId") && track.text("availability") == Some("library")
}

/// Les jumeaux lus dans les playlists relues (`playlists` : par clé de collection). Un titre d'ailleurs
/// encore cité par sa playlist n'a pas de jumeau ; un morceau qui en vaut deux n'en reçoit aucun.
pub fn twins_in_playlists(
    kept: &[KeptMusicTrack],
    collections: &[KeptMusicCollection],
    playlists: &HashMap<String, Vec<TrackRef>>,
) -> Vec<(String, TrackRef)> {
    let mut out: Vec<(String, TrackRef)> = Vec::new();
    for copy in kept.iter().filter(|copy| copy.origin == "external") {
        if out.iter().any(|(key, _)| *key == copy.track_key) {
            continue;
        }
        let own = twin(&kept_to_track(copy, None));
        let mut found: Option<&TrackRef> = None;
        let mut cited = false;
        for collection in collections
            .iter()
            .filter(|collection| collection.kind == "playlist" && collection.track_keys.contains(&copy.track_key))
        {
            let Some(now) = playlists.get(&collection.key) else {
                continue;
            };
            if now.iter().any(|track| track.key() == copy.track_key) {
                cited = true;
                break;
            }
            let mut same = now
                .iter()
                .filter(|track| is_library(track) && same_recording_of(&own, &twin(track)));
            if let (Some(first), None) = (same.next(), same.next()) {
                found = found.or(Some(first));
            }
        }
        if let Some(track) = found.filter(|_| !cited) {
            out.push((copy.track_key.clone(), track.clone()));
        }
    }
    out
}
