//! Les pages consultées (`useRecordVisit`, `readRecentVisits`) : la règle est au moteur (`octave.page` ›
//! `recordVisit`, `recentVisits`) ; ici, la lecture et l'écriture de la clé de l'appareil
//! (`tentacle_octave_recent_visits`), pour l'identité de la séance (« serveur|compte », `octaveOwner`).

use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::{device, engine, session};

use super::door;
use super::models::{Album, Artist};

/// Clé de stockage de l'appareil : ne jamais la renommer.
const KEY: &str = "tentacle_octave_recent_visits";

fn owner(cx: &App) -> Option<String> {
    let view = session::view(cx)?;
    Some(format!("{}|{}", view.server_url, view.user_id))
}

/// Une page d'album ou d'artiste vient de s'ouvrir.
pub fn record(kind: &'static str, item: Value, cx: &mut App) {
    let Some(owner) = owner(cx) else { return };
    let stored = device::get(KEY, cx);
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let ask = json!({ "type": "page", "op": "recordVisit", "stored": stored, "owner": owner, "kind": kind, "item": item, "at": at });
        if let Ok(told) = door::ask(&client, ask).await
            && let Some(next) = told.get("stored").and_then(Value::as_str)
        {
            let next = next.to_owned();
            cx.update(|cx| device::set(KEY, &next, cx));
        }
    })
    .detach();
}

/// Les étagères de la recherche avant la frappe (`buildRecentShelves`, au moteur) : les albums et les artistes
/// consultés sur cet appareil, puis les récents de l'accueil d'Octave (`forYou`).
pub async fn recent(
    client: tentacle_client::Client,
    stored: Option<String>,
    owner: Option<String>,
) -> (Vec<Album>, Vec<Artist>) {
    let Some(owner) = owner else { return Default::default() };
    let home = super::music::music(&client, tentacle_client::MusicCall::Home)
        .await
        .ok()
        .and_then(|home| home.get("forYou").cloned());
    let ask = json!({ "type": "page", "op": "recentVisits", "stored": stored, "owner": owner, "home": home });
    let Ok(told) = door::ask(&client, ask).await else {
        return Default::default();
    };
    let list = |field: &str| -> Vec<Value> { told.get(field).and_then(Value::as_array).cloned().unwrap_or_default() };
    (
        list("shelfAlbums").iter().filter_map(Album::from_value).collect(),
        list("shelfArtists").iter().filter_map(Artist::from_value).collect(),
    )
}

/// Ce qu'il faut pour `recent` : la valeur gardée et l'identité.
pub fn source(cx: &App) -> (Option<String>, Option<String>) {
    (device::get(KEY, cx), owner(cx))
}
