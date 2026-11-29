//! Jumeler une TV EN DIRECT par Quick Connect, contre le Jellyfin jetable du banc : le moteur de la « TV »
//! demande un code, un compte l'autorise chez Jellyfin (comme depuis son téléphone : `POST /QuickConnect/Authorize`),
//! le moteur le voit (`session/quickConnect` → `authorized`) et la session de la TV s'ouvre au nom de ce compte.
//! Coupé sans `TENTACLE_LIVE=1`.

mod live;

use std::time::Duration;

use live::http;
use serde_json::json;

#[test]
fn a_tv_pairs_through_quick_connect_without_a_tentacle_server() {
    let Some(banc) = live::banc() else { return };
    let engine = live::Engine::start("quick-connect", "tv");

    let started = live::ok(&json!({ "domain": "session", "type": "quickConnectStart", "baseUrl": banc.jellyfin }));
    let code = started["code"].as_str().expect("un code").to_owned();
    live::report(&format!("code Quick Connect : {} caractères", code.len()));

    // Le compte autorise le code, avec SON jeton (le geste du téléphone ou du web de Jellyfin).
    let authorize = format!(
        "{}/QuickConnect/Authorize?code={code}&userId={}",
        banc.jellyfin, banc.second_user_id
    );
    let authorized = http::request("POST", &authorize, Some(&banc.second_token), None);
    live::report(&format!("Jellyfin /QuickConnect/Authorize : {}", authorized.status));
    assert_eq!(authorized.status, 200, "Jellyfin accepte l'autorisation");

    let outcome = engine.wait_event(Duration::from_secs(30), |event| {
        event["domain"] == "session" && event["type"] == "quickConnect" && event["state"] != "waiting"
    });
    live::report(&format!(
        "session/quickConnect : {}",
        outcome
            .as_ref()
            .map_or("(rien en 30 s)".to_owned(), |e| e["state"].to_string())
    ));
    assert_eq!(outcome.map(|event| event["state"].clone()), Some(json!("authorized")));

    let opened = engine.wait_event(Duration::from_secs(10), |event| {
        event["domain"] == "session" && event["type"] == "changed"
    });
    live::report(&format!("session/changed : {}", opened.is_some()));
    let current = live::ok(&json!({ "domain": "session", "type": "current" }));
    live::report(&format!(
        "session de la TV : mode {} au nom de {}",
        current["mode"], current["userName"]
    ));
    assert_eq!(current["mode"], "direct");
    assert_eq!(
        current["userName"],
        banc.second_user.as_str(),
        "la TV est ouverte au nom du compte qui a autorisé"
    );
}
