//! CE QU'UNE RANGÉE DIT D'ELLE-MÊME : se lit-elle, quelle est son image. Posé sur chaque titre, album, artiste et playlist
//! d'une réponse, où qu'il soit dedans.

use serde_json::{Map, Value};

use super::cover::ready_covers;
use crate::context::CoreContext;
use crate::octave::playability::{TrackPlayability, playability_now};
use crate::octave::state::OctaveState;
use crate::octave::track::Track;

/// Les champs posés pour l'écran : un titre qui revient au moteur les perd.
pub(crate) const DRESSED: [&str; 5] = ["playability", "artwork", "covers", "owned", "ownership"];

/// Rien d'une rangée ne s'y trouve.
const LEAVES: [&str; 5] = ["mbids", "format", "stats", "order", "sharing"];

/// Un titre porte sa disponibilité ; un album, un artiste, une playlist, non.
fn is_track(fields: &Map<String, Value>) -> bool {
    fields.get("key").is_some_and(Value::is_string) && fields.get("availability").is_some_and(Value::is_string)
}

/// `null` : il se lit. PUR.
fn told(playability: TrackPlayability) -> Value {
    if playability.state == "playable" {
        return Value::Null;
    }
    serde_json::to_value(playability).unwrap_or(Value::Null)
}

/// Les images d'une playlist : sa mosaïque, sinon la sienne (`playlistCoverUrls`).
fn covers(fields: &Map<String, Value>, cover: &impl Fn(&Value) -> Value) -> Option<Value> {
    let mosaic = fields.get("mosaic")?.as_array().filter(|cells| !cells.is_empty())?;
    Some(Value::Array(mosaic.iter().map(cover).collect()))
}

fn walk(value: &mut Value, octave: &OctaveState, cover: &impl Fn(&Value) -> Value) {
    match value {
        Value::Array(items) => {
            for item in items {
                walk(item, octave, cover);
            }
        }
        Value::Object(fields) => {
            for (name, child) in fields.iter_mut() {
                if (child.is_object() || child.is_array()) && !LEAVES.contains(&name.as_str()) {
                    walk(child, octave, cover);
                }
            }
            if is_track(fields) {
                // Le titre se lit sans être recopié : ses champs lui sont rendus aussitôt.
                let track = Track(std::mem::take(fields));
                let playability = told(playability_now(&track, &octave.book));
                *fields = track.0;
                fields.insert("playability".to_owned(), playability);
            }
            let image = fields.get("artworkUrl").or_else(|| fields.get("imageUrl"));
            if let Some(artwork) = image.map(cover) {
                if let Some(covers) = covers(fields, cover) {
                    fields.insert("covers".to_owned(), covers);
                }
                fields.insert("artwork".to_owned(), artwork);
            }
        }
        _ => {}
    }
}

/// Habille toute une réponse.
pub(super) fn dress(context: &CoreContext, answer: &mut Value) {
    let cover = ready_covers(context);
    context.read_state(|octave: &OctaveState| walk(answer, octave, &cover));
}

/// Les mêmes, hors d'une réponse.
pub(super) fn dress_tracks<'a>(context: &CoreContext, tracks: impl Iterator<Item = &'a mut Value>) {
    let cover = ready_covers(context);
    context.read_state(|octave: &OctaveState| {
        for track in tracks {
            walk(track, octave, &cover);
        }
    });
}
