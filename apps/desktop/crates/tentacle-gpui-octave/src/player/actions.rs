//! Les GESTES du lecteur d'Octave, tels que les pages et la barre les font (repris de l'écran
//! Dioxus, `player/actions.rs`) : chacun part au moteur (`octave.player`), sa réponse met
//! l'instantané à jour tout de suite (« Pause » paraît au clic, le son suit).

use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use super::runtime;
use crate::data::door;
use crate::data::models::Track;

fn send(action: Value, cx: &mut App) {
    let player = runtime::get(cx);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        if let Ok(told) = door::player(&client, action).await {
            player.update(cx, |player, cx| player.apply(&told, cx));
        }
    })
    .detach();
}

fn raw(tracks: &[Track]) -> Vec<Value> {
    tracks.iter().map(|track| track.raw.clone()).collect()
}

/// Jouer une liste à partir du titre `index` ; `context` : d'où elle vient (`album:<id>`…).
pub fn play_list(tracks: &[Track], index: usize, context: Option<String>, cx: &mut App) {
    // Un titre LANCÉ depuis des résultats de recherche entre dans « Titres récemment recherchés »
    // (`watchSearchPicks` : la file d'une recherche, son titre en cours).
    if crate::data::search_history::query_of_context(context.as_deref()).is_some()
        && let Some(track) = tracks.get(index)
    {
        crate::data::search_history::remember_track(track, cx);
    }
    send(
        json!({ "do": "playList", "tracks": raw(tracks), "index": index, "contextId": context }),
        cx,
    );
}

/// Lecture aléatoire d'une liste.
pub fn play_shuffled(tracks: &[Track], context: String, cx: &mut App) {
    send(
        json!({ "do": "playShuffled", "tracks": raw(tracks), "contextId": context }),
        cx,
    );
}

/// Un titre touché dans la rubrique « Suggestions pour la suite » de la page d'une playlist (S1205) : le moteur y
/// saute dans la file de cette playlist, sinon la lance (`tracks` : la playlist, dans l'ordre affiché).
pub fn play_suggestion(playlist: &str, key: &str, tracks: &[Track], cx: &mut App) {
    send(
        json!({ "do": "playSuggestion", "playlistId": playlist, "key": key, "tracks": raw(tracks) }),
        cx,
    );
}

/// Un geste simple : `toggle`, `next`, `previous`, `stop`, `clear`, `toggleMute`, `retry`.
pub fn simple(action: &'static str, cx: &mut App) {
    send(json!({ "do": action }), cx);
}

pub fn seek(position_ms: f64, cx: &mut App) {
    send(json!({ "do": "seek", "positionMs": position_ms }), cx);
}

pub fn set_volume(volume: f64, cx: &mut App) {
    send(json!({ "do": "setVolume", "volume": volume.clamp(0.0, 1.0) }), cx);
}

/// Un geste sur la file (`setShuffle`, `cycleRepeat`, `jumpTo`, `remove`, `move`…).
pub fn queue(gesture: Value, cx: &mut App) {
    send(json!({ "do": "queue", "gesture": gesture }), cx);
}

/// « Lire ensuite » (`next`) et « Ajouter à la file d'attente ».
pub fn play_next(tracks: &[Track], next: bool, cx: &mut App) {
    let kind = if next { "playNext" } else { "enqueue" };
    queue(json!({ "type": kind, "tracks": raw(tracks) }), cx);
}

/// Aléatoire allumé / éteint (la file le garde).
pub fn toggle_shuffle(cx: &mut App) {
    let on = runtime::existing(cx).is_some_and(|player| player.read(cx).queue.shuffle);
    queue(json!({ "type": "setShuffle", "on": !on }), cx);
}

/// Répétition : aucune → tout → un.
pub fn cycle_repeat(cx: &mut App) {
    queue(json!({ "type": "cycleRepeat" }), cx);
}

/// Lire une collection depuis sa carte (`useCollectionPlayback().play`) : ses titres, puis la lecture.
pub fn play_collection(kind: &'static str, id: &str, cx: &mut App) {
    let client = engine::client(cx);
    let id = id.to_owned();
    cx.spawn(async move |cx| {
        let tracks = match kind {
            "album" => crate::data::music::album(client, id.clone())
                .await
                .map(|album| album.tracks),
            _ => crate::data::music::playlist(client, id.clone())
                .await
                .map(|detail| detail.tracks()),
        };
        if let Ok(tracks) = tracks {
            cx.update(|cx| play_list(&tracks, 0, Some(format!("{kind}:{id}")), cx));
        }
    })
    .detach();
}
