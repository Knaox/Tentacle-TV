//! Où en est une collection gardée (`offlineCollection` du moteur) — le bouton « Garder hors ligne » d'un album
//! ou d'une playlist et la place qu'elle prend : redemandé à chaque relecture de la musique gardée ET à chaque
//! changement de sa liste de titres (un titre ajouté à une playlist change la réponse sans rien changer sur
//! l'appareil : le bouton disait « Gardé » d'une playlist dont un titre ne l'était pas).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use super::door;
use super::models::Track;
use super::offline;

#[derive(Default)]
struct Collections {
    /// La réponse de chaque collection, avec la génération et l'empreinte de titres qui l'ont donnée.
    answers: HashMap<String, (u64, u64, Value)>,
    asked: HashSet<String>,
}

impl Global for Collections {}

/// L'état de la collection `whole_key` (`album:<clé>`, `playlist:<clé>`) pour ces titres ; rien tant que le
/// moteur n'a pas répondu POUR CETTE LISTE.
pub fn collection(whole_key: &str, tracks: &[Track], cx: &mut App) -> Option<Value> {
    let kept = offline::kept(cx)?;
    let generation = offline::generation(cx);
    let print = fingerprint(tracks);
    let state = cx.default_global::<Collections>();
    let cached = state.answers.get(whole_key).cloned();
    let stale = cached
        .as_ref()
        .is_none_or(|(at, of, _)| *at != generation || *of != print);
    if stale && state.asked.insert(whole_key.to_owned()) {
        let ask = json!({ "type": "offlineCollection", "wholeKey": whole_key,
            "tracks": offline::raw_tracks(tracks), "surface": kept.surface, "kept": kept.tracks,
            "collections": kept.collections });
        let (client, key) = (engine::client(cx), whole_key.to_owned());
        cx.spawn(async move |cx| {
            let told = door::ask(&client, ask).await.ok();
            cx.update(|cx| {
                let state = cx.default_global::<Collections>();
                state.asked.remove(&key);
                if let Some(told) = told {
                    state.answers.insert(key, (generation, print, told));
                }
                crate::components::fade::poke(cx);
            });
        })
        .detach();
    }
    // La réponse d'une autre génération se garde le temps de la relecture ; celle d'une autre liste de titres,
    // jamais (elle se trompe sur la collection).
    cached.filter(|(_, of, _)| *of == print).map(|(_, _, told)| told)
}

/// L'empreinte de la liste de titres (leurs clés, dans l'ordre).
fn fingerprint(tracks: &[Track]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for track in tracks {
        track.key.hash(&mut hasher);
    }
    hasher.finish()
}
