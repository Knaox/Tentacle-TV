//! Le CŒUR d'un titre (`HeartButton`, `likeOverrides.ts`) : le geste paraît au clic (état optimiste,
//! par clé de titre), part au moteur (`octave.music` › `setFavorite`) et se retire s'il est refusé.
//! Les vues relisent `liked(key, favori connu)` ; la page se redessine à chaque changement.

use std::collections::HashMap;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::engine;

use super::models::Track;
use super::music;

#[derive(Default)]
struct Overrides(HashMap<String, bool>);

impl Global for Overrides {}

/// Ce que les vues observent : un cœur a changé.
pub struct LikesChanged;

struct Tick(Entity<LikesChanged>);

impl Global for Tick {}

fn tick(cx: &mut App) -> Entity<LikesChanged> {
    if let Some(tick) = cx.try_global::<Tick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| LikesChanged);
    cx.set_global(Tick(tick.clone()));
    tick
}

pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, |_, _, cx| cx.notify())
}

fn changed(cx: &mut App) {
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

/// Le titre est-il aimé (le geste en cours l'emporte sur ce que la réponse disait) ?
pub fn liked(track: &Track, cx: &App) -> bool {
    cx.try_global::<Overrides>()
        .and_then(|overrides| overrides.0.get(&track.key).copied())
        .unwrap_or(track.favorite)
}

/// Ce titre a-t-il un cœur : un titre de la bibliothèque, ou de l'extension de musique.
pub fn can_like(track: &Track) -> bool {
    track.jellyfin_id.is_some()
        || track
            .raw
            .pointer("/external/id")
            .is_some_and(serde_json::Value::is_string)
}

/// Aimer / ne plus aimer : tout de suite à l'écran, puis au moteur ; un refus rend l'état d'avant. Un titre de
/// l'EXTENSION de musique passe par son geste (`like` : il entre « en attente » jusqu'à son arrivée dans la
/// bibliothèque, l'avis le dit) ; un titre qui n'est ni de la bibliothèque ni d'elle n'a pas de cœur.
pub fn toggle(track: &Track, cx: &mut App) {
    if !can_like(track) {
        return;
    }
    let external = track
        .raw
        .pointer("/external/id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let next = !liked(track, cx);
    let key = track.key.clone();
    cx.default_global::<Overrides>().0.insert(key.clone(), next);
    changed(cx);
    let client = engine::client(cx);
    let id = track.jellyfin_id.clone();
    cx.spawn(async move |cx| {
        let (refused, pending) = match id {
            Some(id) => {
                let told = music::music(&client, MusicCall::SetFavorite { id, favorite: next }).await;
                (told.is_err(), false)
            }
            None => {
                let call = serde_json::json!({ "type": "extension", "call": "like",
                    "externalId": external.unwrap_or_default(), "liked": next });
                let told = super::door::ask(&client, call).await.unwrap_or_default();
                (told["ok"] != true, next && told["state"] == "pending")
            }
        };
        cx.update(|cx| {
            if refused {
                cx.default_global::<Overrides>().0.insert(key, !next);
                tentacle_gpui_kit::components::toast::failed(cx, tentacle_gpui_kit::t!("music:common.error"));
            } else if pending {
                tentacle_gpui_kit::components::toast::show(cx, tentacle_gpui_kit::t!("music:track.likedPending"));
            }
            engine::invalidate(cx, &engine::QueryKey::new("octave.liked", &()));
            changed(cx);
        });
    })
    .detach();
}
