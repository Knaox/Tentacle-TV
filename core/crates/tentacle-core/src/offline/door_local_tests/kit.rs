//! Le banc de la lecture locale : celui du moteur, plus un titre déjà gardé
//! et l'ouverture d'un profil.

use serde_json::{Value, json};

pub use crate::offline::door_engine_tests::kit::{Bench, original, transfer, types};

/// Le fichier d'un Original gardé par le banc (`original(item, …)`).
pub fn final_path(item_id: &str) -> String {
    format!("/racine/media/{item_id}/original-ms1.mkv")
}

/// Garde l'Original de `item_id` jusqu'au bout ; rend l'identifiant de son
/// fichier. Les évènements du transfert sont relevés.
pub fn kept(bench: &Bench, item_id: &str, body: &[u8]) -> i64 {
    let size = i64::try_from(body.len()).expect("une taille");
    let file = bench.keep(original(item_id, size));
    let (_, request) = transfer(&bench.events());
    bench.deliver(file, &request, body);
    assert_eq!(bench.state(item_id)["status"], "complete");
    file
}

/// La progression d'une lecture locale, telle que le lecteur l'écrit.
pub fn save(bench: &Bench, item_id: &str, position_ticks: i64, played: bool) {
    bench.ask(
        "savePlaybackState",
        json!({ "itemId": item_id, "positionTicks": position_ticks, "played": played, "queueForSync": true }),
    );
}

pub fn source(bench: &Bench, item_id: &str) -> Value {
    bench.ask("localSource", json!({ "itemId": item_id }))
}

pub const PROFILE: &str = "22222222222222222222222222222222";

/// « Qui regarde ? » ouvre un profil : la session active devient la sienne,
/// celle du compte est mise de côté — ce que l'app écrit aujourd'hui.
pub fn enter_profile(bench: &Bench) {
    let platform = &bench.host.platform;
    let account = platform.item("tentacle_user").expect("le compte");
    let token = platform.item("tentacle_token").expect("son jeton");
    platform.set_item(
        "tentacle_account_session",
        &json!({ "token": token, "user": account }).to_string(),
    );
    let marker = json!({ "id": PROFILE, "name": "Léa", "kind": "member", "color": "#a855f7" });
    platform.set_item("tentacle_profile_session", &marker.to_string());
    platform.set_item("tentacle_token", "jeton-du-profil");
    platform.set_item("tentacle_user", &json!({ "Id": PROFILE, "Name": "Léa" }).to_string());
    let restored = bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], PROFILE, "{restored}");
}

/// Le profil se referme : la session du compte revient de la réserve.
pub fn leave_profile(bench: &Bench) {
    let platform = &bench.host.platform;
    let stash = platform.item("tentacle_account_session").expect("la réserve");
    let stash: Value = serde_json::from_str(&stash).expect("du JSON");
    platform.set_item("tentacle_token", stash["token"].as_str().expect("un jeton"));
    platform.set_item("tentacle_user", stash["user"].as_str().expect("un compte"));
    let context = bench.host.context();
    for key in ["tentacle_profile_session", "tentacle_account_session"] {
        let removed = bench.host.block_on(context.services.store.remove(key));
        assert!(removed.is_ok(), "{key}");
    }
    bench.host.ask(json!({ "domain": "session", "type": "restore" }));
}
