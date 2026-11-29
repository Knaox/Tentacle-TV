//! L'HISTORIQUE de la recherche d'Octave — `useOctaveSearchHistory` : celui du COMPTE quand le serveur le garde
//! (`octave.searchHistory` ← `music.searchHistory` : le bureau, le web et le mobile voient les mêmes), sinon celui de
//! CET appareil (`tentacle_octave_recent_searches`, `tentacle_octave_recent_search_tracks`). Le moteur lit, écrit et
//! fusionne (`searchHistory` › `device`, `music` › `searchHistory*`). Une recherche validée passe en tête, ✕
//! l'oublie ; un titre LANCÉ depuis des résultats entre dans « Titres récemment recherchés »
//! (`useSearchPickRecorder`) ; « Tout effacer » oublie tout. Avec le compte : l'historique de l'appareil lui est versé
//! UNE fois (`SEARCH_HISTORY_SYNCED_KEY`), et l'appareil en garde le MIROIR (ce qui s'affiche hors ligne).

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::{engine, session};

use super::models::Track;
use super::{door, music};

/// Ce que la recherche vide montre (`RECENT_QUERIES_SHOWN`, `RECENT_TRACKS_SHOWN`).
const QUERIES_SHOWN: usize = 8;
const TRACKS_SHOWN: usize = 6;

#[derive(Default)]
struct History {
    queries: Option<Vec<String>>,
    tracks: Vec<Track>,
    loading: bool,
}

impl Global for History {}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64)
}

/// Le compte garde-t-il l'historique (`useSearchHistoryScope`) ?
fn account(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.searchHistory" && feature.available)
    })
}

/// Montre un historique (`{ queries: [{ text }], tracks: [{ track }] }` ou la réponse `device`).
fn show(queries: Vec<String>, tracks: &[Value], cx: &mut App) {
    let state = cx.default_global::<History>();
    state.loading = false;
    state.queries = Some(queries.into_iter().take(QUERIES_SHOWN).collect());
    state.tracks = tracks
        .iter()
        .filter_map(|entry| Track::from_value(&entry["track"]))
        .take(TRACKS_SHOWN)
        .collect();
    crate::components::fade::poke(cx);
}

fn texts(list: &Value, field: Option<&str>) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| match field {
            Some(field) => entry[field].as_str(),
            None => entry.as_str(),
        })
        .map(str::to_owned)
        .collect()
}

/// L'historique de l'APPAREIL, avec un geste éventuel (`push`, `remove`, `pickTrack`, `forgetTrack`, `clear`,
/// `mirror`, `markSynced`).
async fn device(gesture: Value, client: &tentacle_client::Client) -> Option<Value> {
    let mut intent = json!({ "type": "searchHistory", "op": "device", "now": now_ms() });
    if let (Some(intent), Some(gesture)) = (intent.as_object_mut(), gesture.as_object()) {
        intent.extend(gesture.clone());
    }
    door::ask(client, intent).await.ok()
}

/// Montre la réponse `device` (après un geste, la liste NOUVELLE est `deviceSearches`).
fn show_device(told: &Value, cx: &mut App) {
    let queries = if told["deviceSearches"].is_array() {
        texts(&told["deviceSearches"], None)
    } else {
        texts(&told["recentQueries"], None)
    };
    show(
        queries,
        told["recentTracks"].as_array().map_or(&[][..], Vec::as_slice),
        cx,
    );
}

/// Un geste, puis ce qui se montre : au compte (et son miroir) ou sur l'appareil.
fn gesture(account_call: Option<MusicCall>, device_gesture: Value, cx: &mut App) {
    let client = engine::client(cx);
    let in_account = account(cx);
    cx.spawn(async move |cx| {
        if in_account
            && let Some(call) = account_call
            && let Ok(history) = music::music(&client, call).await
        {
            let _ = device(json!({ "mirror": history }), &client).await;
            cx.update(|cx| {
                let tracks = history["tracks"].as_array().map_or(&[][..], Vec::as_slice);
                show(texts(&history["queries"], Some("text")), tracks, cx);
            });
            return;
        }
        if let Some(told) = device(device_gesture, &client).await {
            cx.update(|cx| show_device(&told, cx));
        }
    })
    .detach();
}

/// La première lecture : le compte (en lui versant d'abord, une fois, l'historique de l'appareil), sinon l'appareil.
fn read(cx: &mut App) {
    let state = cx.default_global::<History>();
    if state.loading {
        return;
    }
    state.loading = true;
    let client = engine::client(cx);
    let in_account = account(cx);
    cx.spawn(async move |cx| {
        let local = device(json!({ "markSynced": false }), &client).await;
        if let Some(told) = &local {
            let told = told.clone();
            cx.update(|cx| show_device(&told, cx));
        }
        if !in_account {
            return;
        }
        let synced = local.as_ref().is_some_and(|told| told["synced"] == true);
        let mine = local.as_ref().and_then(|told| told["history"].as_object().cloned());
        let has_some = mine.as_ref().is_some_and(|history| {
            history
                .get("queries")
                .and_then(Value::as_array)
                .is_some_and(|list| !list.is_empty())
                || history
                    .get("tracks")
                    .and_then(Value::as_array)
                    .is_some_and(|list| !list.is_empty())
        });
        let call = match mine {
            Some(history) if !synced && has_some => MusicCall::SearchHistoryAdd {
                body: Value::Object(history),
            },
            _ => MusicCall::SearchHistory,
        };
        if let Ok(history) = music::music(&client, call).await {
            let _ = device(json!({ "mirror": history, "markSynced": !synced }), &client).await;
            cx.update(|cx| {
                let tracks = history["tracks"].as_array().map_or(&[][..], Vec::as_slice);
                show(texts(&history["queries"], Some("text")), tracks, cx);
            });
        }
    })
    .detach();
}

/// Les recherches récentes ; la première lecture part d'ici.
pub fn recents(cx: &mut App) -> Vec<String> {
    let known = cx.default_global::<History>().queries.clone();
    if known.is_none() {
        read(cx);
    }
    known.unwrap_or_default()
}

/// Les titres récemment recherchés (six au plus, le plus récent en tête).
pub fn recent_tracks(cx: &mut App) -> Vec<Track> {
    if cx.default_global::<History>().queries.is_none() {
        read(cx);
    }
    cx.default_global::<History>().tracks.clone()
}

/// Une recherche validée : en tête.
pub fn remember(query: &str, cx: &mut App) {
    let query = query.trim();
    if query.is_empty() {
        return;
    }
    let body = json!({ "queries": [{ "text": query, "at": now_ms() }] });
    gesture(Some(MusicCall::SearchHistoryAdd { body }), json!({ "push": query }), cx);
}

pub fn forget(query: &str, cx: &mut App) {
    let body = json!({ "kind": "query", "text": query });
    gesture(
        Some(MusicCall::SearchHistoryForget { body }),
        json!({ "remove": query }),
        cx,
    );
}

/// Un titre LANCÉ depuis des résultats de recherche (`watchSearchPicks`) : en tête des titres récents.
pub fn remember_track(track: &Track, cx: &mut App) {
    let body = json!({ "tracks": [{ "track": track.raw, "at": now_ms() }] });
    gesture(
        Some(MusicCall::SearchHistoryAdd { body }),
        json!({ "pickTrack": track.raw }),
        cx,
    );
}

pub fn forget_track(key: &str, cx: &mut App) {
    cx.default_global::<History>().tracks.retain(|track| track.key != key);
    let body = json!({ "kind": "track", "key": key });
    gesture(
        Some(MusicCall::SearchHistoryForget { body }),
        json!({ "forgetTrack": key }),
        cx,
    );
}

/// « Tout effacer » : recherches ET titres, tout de suite à l'écran, puis au compte et sur l'appareil.
pub fn clear_all(cx: &mut App) {
    let state = cx.default_global::<History>();
    state.queries = Some(Vec::new());
    state.tracks.clear();
    let body = json!({ "kind": "all" });
    gesture(
        Some(MusicCall::SearchHistoryForget { body }),
        json!({ "clear": true }),
        cx,
    );
    crate::components::fade::poke(cx);
}

/// Le contexte d'une file lancée depuis des résultats (`search:<requête>`, `queryOfContext`) : la requête.
pub fn query_of_context(context: Option<&str>) -> Option<String> {
    let query = context?.strip_prefix("search:")?;
    let query = query
        .strip_suffix(":side")
        .or_else(|| query.strip_suffix(":tracks"))
        .unwrap_or(query)
        .trim();
    (!query.is_empty()).then(|| query.to_owned())
}

#[cfg(test)]
mod tests {
    use super::query_of_context;

    #[test]
    fn la_requete_d_une_file_lancee_depuis_des_resultats() {
        assert_eq!(query_of_context(Some("search:daft punk")).as_deref(), Some("daft punk"));
        assert_eq!(query_of_context(Some("search:daft:tracks")).as_deref(), Some("daft"));
        assert_eq!(query_of_context(Some("search: ")), None);
        assert_eq!(query_of_context(Some("album:x")), None);
        assert_eq!(query_of_context(None), None);
    }
}
