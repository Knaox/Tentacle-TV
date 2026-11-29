//! Le relais d'un lien que le cœur ne lit plus, par la porte : un lien Spotify part au cœur ; son travail échoue en
//! `unavailable` ; l'extension de doublure (« demo ») qui lit Spotify relit la playlist, un second travail part avec
//! la playlist lue — et l'écran, qui sonde toujours le PREMIER travail, reçoit le bilan du second.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const LINK: &str = "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M";

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("octave");
    intent["type"] = json!("import");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

/// `read` : la réponse de l'extension à la lecture du lien (statut, corps).
fn host_with(music: &str, read: (u16, &'static str)) -> (TestHost, Rc<Cell<u32>>) {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{ "version": "1.50.0" }"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = format!(r#"[{{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {music} }}]"#);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, &active);
    let reads = Rc::new(Cell::new(0));
    let counted = reads.clone();
    host.http.handle(move |request| {
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or(Value::Null);
        let (status, answer) = match (request.method, path_and_query(&request.url)) {
            (HttpMethod::Post, "/api/music/import") if body["url"].is_string() => (200, r#"{ "jobId": "j1" }"#),
            (HttpMethod::Post, "/api/music/import") => (200, r#"{ "jobId": "j2" }"#),
            (HttpMethod::Get, "/api/music/import/j1") => (200, r#"{ "stage": "failed", "failure": "unavailable" }"#),
            (HttpMethod::Get, "/api/music/import/j2") => (
                200,
                r#"{ "stage": "done", "total": 2, "matched": 2, "found": 2, "result": { "playlistId": "pl",
                    "name": "Mix", "source": "spotify", "total": 2, "added": 2, "truncated": false, "absent": [] } }"#,
            ),
            (HttpMethod::Post, "/api/plugins/demo/music/import/read") => {
                counted.set(counted.get() + 1);
                read
            }
            _ => return None,
        };
        Some(Ok(json_response(status, answer)))
    });
    (host, reads)
}

const READS_SPOTIFY: &str = r#"{ "search": "/music/search", "resolve": "/music/resolve", "importRead": "/music/import/read",
    "importSources": ["spotify"] }"#;
const PLAYLIST: &str = r#"{ "source": "spotify", "name": "Mix", "tracks": [{ "title": "A" }, { "title": "B" }],
    "truncated": false, "artworkUrl": null }"#;

#[test]
fn un_lien_que_le_coeur_ne_lit_plus_est_relu_par_l_extension_et_l_ecran_suit_le_second_travail() {
    let (host, reads) = host_with(READS_SPOTIFY, (200, PLAYLIST));
    let started = ask(
        &host,
        json!({ "op": "start", "input": { "kind": "url", "url": LINK }, "name": "Soirée" }),
    );
    assert_eq!(started["jobId"], "j1");
    assert_eq!(
        reads.get(),
        0,
        "le cœur lit Spotify : l'extension n'est pas appelée d'abord"
    );
    // Le cœur échoue en « indisponible » : relais.
    let relayed = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    assert_eq!((relayed["jobId"].as_str(), reads.get()), (Some("j2"), 1));
    assert!(relayed["pollMs"].is_number(), "on sonde la suite : {relayed}");
    let imports = host.http.requests();
    let second = imports
        .iter()
        .filter(|request| path_and_query(&request.url) == "/api/music/import")
        .nth(1)
        .and_then(|request| serde_json::from_slice::<Value>(request.body.as_deref()?).ok())
        .expect("un second travail");
    assert_eq!(
        (second["playlist"]["name"].as_str(), second["name"].as_str()),
        (Some("Mix"), Some("Soirée"))
    );
    assert!(
        second.get("url").is_none(),
        "le second reçoit la playlist lue, pas le lien"
    );
    // L'écran sonde toujours le premier : il reçoit le bilan du second, et rien n'est relu.
    let done = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    assert_eq!(done["view"]["phase"], "done", "{done}");
    assert_eq!(done["view"]["report"]["kept"], 2);
    assert_eq!(reads.get(), 1);
}

#[test]
fn le_refus_de_l_extension_est_l_echec_dit_et_sans_elle_l_echec_du_coeur_vaut() {
    let (host, _) = host_with(READS_SPOTIFY, (403, r#"{ "error": "private" }"#));
    ask(&host, json!({ "op": "start", "input": { "kind": "url", "url": LINK } }));
    let failed = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    assert_eq!(failed["view"]["failure"], "private", "{failed}");
    assert!(failed["pollMs"].is_null());
    // Une extension qui ne lit pas Spotify : l'échec du cœur, tel quel.
    let (host, reads) = host_with(
        r#"{ "search": "/music/search", "resolve": "/music/resolve" }"#,
        (200, PLAYLIST),
    );
    ask(&host, json!({ "op": "start", "input": { "kind": "url", "url": LINK } }));
    let failed = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    assert_eq!(
        (failed["view"]["failure"].as_str(), reads.get()),
        (Some("unavailable"), 0)
    );
}
