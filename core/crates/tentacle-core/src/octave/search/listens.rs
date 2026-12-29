//! CE QU'ON A ÉCOUTÉ, gardé sur l'appareil pour le « déjà écouté » de la recherche (`searchListens.ts`, `searchPicks.ts`) :
//! chaque titre dont le PREMIER SON est sorti, avec la recherche qui l'a lancé et l'album d'où il venait ; et les titres
//! CHOISIS dans des résultats, qui rejoignent l'historique. Le moteur connaît l'écoute : il note seul, sans que l'écran
//! regarde le lecteur. Rien ne part au serveur, hors les titres choisis quand le compte garde l'historique.
//!
//! Seulement quand la musique est de toute l'app (`MusicScope::App`) : le bureau tient son propre carnet.

use serde_json::{Value, json};

use super::history;
use crate::context::CoreContext;
use crate::octave::queue::current_item;
use crate::octave::rows::undressed;
use crate::octave::state::OctaveState;

/// Clé de stockage : ne jamais la renommer (l'historique de l'appareil y vit).
pub(super) const SEARCH_LISTENS_KEY: &str = "tentacle_octave_search_listens";
pub(super) const LISTENS_MAX: usize = 40;

/// Ce qui a déjà été noté.
#[derive(Default)]
struct Noted {
    /// L'entrée dont le premier son est sorti.
    sounded: Option<String>,
    /// Le dernier lancement vu, et le titre qu'il jouait.
    launch: u64,
    playing: Option<String>,
}

/// La recherche dont vient une file : `search:<requête>`, et ses listes (`:side`, `:tracks`, `:top`).
pub(super) fn query_of_context(context_id: Option<&str>) -> Option<String> {
    let query = context_id?.strip_prefix("search:")?;
    let query = [":side", ":tracks", ":top"]
        .iter()
        .find_map(|suffix| query.strip_suffix(suffix))
        .unwrap_or(query)
        .trim();
    (!query.is_empty()).then(|| query.to_owned())
}

/// Où ouvrir l'album d'un titre écouté.
fn album_target(track: &Value, context_id: Option<&str>) -> Option<String> {
    if let Some(id) = track["album"]["jellyfinId"].as_str().filter(|id| !id.is_empty()) {
        return Some(id.to_owned());
    }
    let id = context_id?.strip_prefix("album:")?;
    (!id.is_empty()).then(|| id.to_owned())
}

fn same_track(listen: &Value, key: &Value) -> bool {
    listen["track"]["key"] == *key
}

/// Le titre écouté passe en tête (`withListen`). Réécouté hors d'une recherche, il GARDE celle qui l'avait fait découvrir.
fn with_listen(list: Vec<Value>, track: &Value, context_id: Option<&str>, at: i64) -> Vec<Value> {
    let key = &track["key"];
    let before = list.iter().find(|listen| same_track(listen, key));
    let kept = |name: &str| before.map_or(Value::Null, |before| before[name].clone());
    let query = query_of_context(context_id).map_or_else(|| kept("query"), Value::from);
    let album = album_target(track, context_id).map_or_else(|| kept("albumTarget"), Value::from);
    let first = json!({ "track": track, "query": query, "albumTarget": album, "at": at });
    std::iter::once(first)
        .chain(list.into_iter().filter(|listen| !same_track(listen, key)))
        .take(LISTENS_MAX)
        .collect()
}

fn is_listen(listen: &Value) -> bool {
    let track = &listen["track"];
    let text_or_null = |value: &Value| value.is_null() || value.is_string();
    track["key"].is_string()
        && track["title"].is_string()
        && track["artists"].is_array()
        && listen["at"].is_number()
        && text_or_null(&listen["query"])
        && text_or_null(&listen["albumTarget"])
}

pub(super) async fn read(context: &CoreContext) -> Vec<Value> {
    let stored = context.services.store.get_json::<Vec<Value>>(SEARCH_LISTENS_KEY).await;
    let listens = stored.ok().flatten().unwrap_or_default();
    listens.into_iter().filter(is_listen).take(LISTENS_MAX).collect()
}

async fn write(context: &CoreContext, listens: &[Value]) {
    // Un stockage plein ou refusé : la page marche quand même.
    let _ = context.services.store.set_json(SEARCH_LISTENS_KEY, &listens).await;
}

/// Des recherches oubliées emportent le lien de leurs écoutes ; les titres restent.
pub(super) async fn forget_queries(context: &CoreContext, queries: &[String]) {
    let folded: Vec<String> = queries.iter().map(|query| query.trim().to_lowercase()).collect();
    let mut listens = read(context).await;
    let mut changed = false;
    for listen in &mut listens {
        let linked = listen["query"]
            .as_str()
            .is_some_and(|query| folded.contains(&query.to_lowercase()));
        if linked {
            listen["query"] = Value::Null;
            changed = true;
        }
    }
    if changed {
        write(context, &listens).await;
    }
}

/// Ce que ce geste donne à noter : `(le titre et sa file, si son premier son sort ; le titre, s'il vient d'être choisi)`.
type News = (Option<(Value, Option<String>)>, Option<Value>);

fn news(octave: &OctaveState, noted: &mut Noted) -> News {
    let Some(item) = current_item(&octave.queue) else {
        noted.playing = None;
        noted.launch = octave.launches;
        return (None, None);
    };
    let track = || undressed(&serde_json::to_value(&item.track).unwrap_or(Value::Null));
    let context_id = octave.queue.context_id.clone();
    let key = item.track.key().to_owned();
    // Seul un LANCEMENT compte : l'enchaînement, « Suivant », un ajout à la file ne changent pas ce qui a été choisi.
    let launched = octave.launches != noted.launch && noted.playing.as_ref() != Some(&key);
    let picked = (launched && query_of_context(context_id.as_deref()).is_some()).then(track);
    noted.launch = octave.launches;
    noted.playing = Some(key);
    let sounded = octave.player.snapshot.phase == "playing" && noted.sounded.as_ref() != Some(&item.uid);
    if sounded {
        noted.sounded = Some(item.uid.clone());
    }
    (sounded.then(|| (track(), context_id)), picked)
}

/// Après tout geste qui a touché la file ou le lecteur (`listening/follow.rs`).
pub(crate) fn settle(context: &CoreContext) {
    let mut noted = context.with_state(|noted: &mut Noted| std::mem::take(noted));
    let (sounded, picked) = context.read_state(|octave: &OctaveState| news(octave, &mut noted));
    context.with_state(|state: &mut Noted| *state = noted);
    if sounded.is_none() && picked.is_none() {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        if let Some((track, context_id)) = sounded {
            let listens = with_listen(read(&task).await, &track, context_id.as_deref(), task.now_ms());
            write(&task, &listens).await;
        }
        if let Some(track) = picked {
            history::remember_track(&task, &track).await;
        }
    });
}
