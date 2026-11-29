//! Ce que le serveur et le compte permettent de PARTAGER — la porte `playlistSharing` du moteur
//! (`useMusicPlaylistShareAvailable`, `useMusicPlaylistMembersAvailable`) : demandée une fois, puis gardée.
//! Rien tant qu'elle n'a pas répondu (aucun « Partager » avant que le serveur l'ait dit).

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use super::door;

#[derive(Default)]
struct Sharing {
    /// La réponse (`shareLink`, `members`) ; `None` : pas encore sue.
    told: Option<Value>,
    asked: bool,
}

impl Global for Sharing {}

fn told(field: &str, cx: &mut App) -> bool {
    let state = cx.default_global::<Sharing>();
    if let Some(told) = &state.told {
        return told[field].as_bool().unwrap_or(false);
    }
    if !state.asked {
        state.asked = true;
        let client = engine::client(cx);
        cx.spawn(async move |cx| {
            let told = door::ask(&client, json!({ "type": "playlistSharing" })).await.ok();
            cx.update(|cx| {
                cx.default_global::<Sharing>().told = Some(told.unwrap_or(Value::Null));
                crate::components::fade::poke(cx);
            });
        })
        .detach();
    }
    false
}

/// « Partager un lien » se propose-t-il ? Faux tant que ce n'est pas su.
pub fn share_link(cx: &mut App) -> bool {
    told("shareLink", cx)
}

/// « Partager avec… » et « Personnes » se proposent-ils (`music.playlistMembers`) ? Faux tant que ce n'est pas su.
pub fn members(cx: &mut App) -> bool {
    told("members", cx)
}
