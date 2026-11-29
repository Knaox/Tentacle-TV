//! Le domaine, éprouvé PAR LA PORTE avec les réponses d'un vrai Jellyfin.

use serde_json::{Value, json};

use crate::offline::engine::testing::recorded;
use crate::playback::door_testing::ask;

fn recorded_json(name: &str) -> Value {
    serde_json::from_slice(&recorded(name)).expect("du JSON")
}

#[test]
fn the_direct_capabilities_have_the_shape_of_the_server_route() {
    let reply =
        ask(json!({ "domain": "offline", "type": "directCapabilities", "user": recorded_json("users-me.json") }));
    // La même forme que `GET /api/downloads/capabilities` : un client lit la même chose dans les deux modes.
    let expected = json!({
        "downloads": true, "remuxDownloads": true, "lightDownloads": true, "audioConversion": true,
        "lightPresets": ["p1080", "p720", "p480", "pmax"],
    });
    assert_eq!(reply["status"], "ok");
    assert_eq!(reply["data"], expected);
    // Une réponse illisible ne donne aucun droit — et ce n'est pas une erreur.
    let nothing = ask(json!({ "domain": "offline", "type": "directCapabilities", "user": null }));
    assert_eq!(nothing["data"]["downloads"], false);
    assert_eq!(nothing["data"]["lightPresets"], json!([]));
}

#[test]
fn keeping_a_title_needs_the_right_and_an_allowed_library() {
    let user = recorded_json("users-me.json");
    let ancestors = recorded_json("ancestors.json");
    for kind in ["original", "light", "remux"] {
        let reply = ask(json!({
            "domain": "offline", "type": "directMayKeep", "user": user, "ancestors": ancestors, "kind": kind,
        }));
        assert_eq!(reply["data"], true, "{kind}");
    }
    // La bibliothèque du titre est bloquée pour ce compte : rien ne se garde.
    let mut blocked = user.clone();
    blocked["Policy"]["BlockedMediaFolders"] = json!(["AAAAAAAA-0000-0000-0000-000000000001"]);
    let reply = ask(json!({
        "domain": "offline", "type": "directMayKeep", "user": blocked, "ancestors": ancestors, "kind": "original",
    }));
    assert_eq!(reply["data"], false);
    // Un titre dont la bibliothèque ne se lit pas : on ferme.
    let unknown = ask(json!({
        "domain": "offline", "type": "directMayKeep", "user": user, "ancestors": [], "kind": "original",
    }));
    assert_eq!(unknown["data"], false);
}
