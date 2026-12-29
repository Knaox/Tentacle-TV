//! CE QU'UNE RANGÉE DIT D'ELLE-MÊME : se lit-elle, quelle est son image. Posé sur chaque titre, album, artiste et playlist
//! d'une réponse, où qu'il soit dedans.

use serde_json::{Map, Value};

use super::cover::ready_covers;
use super::waiting;
use crate::context::CoreContext;
use crate::octave::door::feature;
use crate::octave::gestures::shelf::has_menu;
use crate::octave::lists::people::{self, Reader};
use crate::octave::playability::{TrackPlayability, playability_now};
use crate::octave::state::OctaveState;
use crate::octave::track::Track;

/// Les champs posés pour l'écran : un titre qui revient au moteur les perd (ceux d'une playlist : `lists/people.rs`).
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

/// Ce que chaque rangée d'une réponse lit, su une fois pour toutes.
struct Dresser<'a, C: Fn(&Value) -> Value> {
    octave: &'a OctaveState,
    cover: C,
    reader: Reader<'a>,
    /// Les ajouts en attente d'une playlist.
    waiting: &'a dyn Fn(&str) -> usize,
    /// Le serveur garde les favoris de la bibliothèque.
    favorites: bool,
}

fn walk<C: Fn(&Value) -> Value>(value: &mut Value, dresser: &Dresser<'_, C>) {
    let (octave, cover) = (dresser.octave, &dresser.cover);
    match value {
        Value::Array(items) => {
            for item in items {
                walk(item, dresser);
            }
        }
        Value::Object(fields) => {
            for (name, child) in fields.iter_mut() {
                if (child.is_object() || child.is_array()) && !LEAVES.contains(&name.as_str()) {
                    walk(child, dresser);
                }
            }
            if people::is_playlist(fields) {
                let waiting = (dresser.waiting)(fields["jellyfinId"].as_str().unwrap_or_default());
                people::put(fields, &dresser.reader, waiting);
            }
            let track = is_track(fields);
            if !track && (fields.contains_key("artworkUrl") || fields.contains_key("imageUrl")) {
                // Un album dit ses titres, un artiste son nom ; une playlist d'ailleurs, son propriétaire.
                let playlist = people::is_playlist(fields) || fields.contains_key("owner");
                let menu = has_menu(fields, playlist, dresser.favorites);
                fields.insert("menu".to_owned(), Value::Bool(menu));
            }
            if track {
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

fn with_dresser(context: &CoreContext, work: impl FnOnce(&mut dyn FnMut(&mut Value))) {
    let cover = ready_covers(context);
    let me = context.session.current().map(|session| session.view().user_id);
    let counts = waiting::counts(context);
    let members = context.capabilities.server_has("music.playlistMembers");
    let favorites = feature(context, "octave.libraryFavorites");
    context.read_state(|octave: &OctaveState| {
        let dresser = Dresser {
            octave,
            cover,
            reader: Reader {
                me: me.as_deref().unwrap_or_default(),
                members,
            },
            waiting: &|playlist: &str| counts.get(playlist).copied().unwrap_or_default(),
            favorites,
        };
        work(&mut |value: &mut Value| walk(value, &dresser));
    });
}

/// Habille toute une réponse.
pub(super) fn dress(context: &CoreContext, answer: &mut Value) {
    with_dresser(context, |walk| walk(answer));
}

/// Les mêmes, hors d'une réponse.
pub(super) fn dress_tracks<'a>(context: &CoreContext, tracks: impl Iterator<Item = &'a mut Value>) {
    with_dresser(context, |walk| {
        for track in tracks {
            walk(track);
        }
    });
}
