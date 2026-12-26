//! Le contrat de musique des extensions, hors ligne : le manifeste validé et
//! les réponses lues comme le TypeScript (cas communs), puis les appels par
//! la porte — une extension de doublure derrière un serveur Tentacle.

use serde::Deserialize;
use serde_json::{Value, json};

use super::gestures::{read_outcome, read_radio_page};
use super::manifest::{find_music_provider, read_plugin_music_manifest};
use super::requests::{fresh_prefetch, source_outcome};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::octave::player::sources::Resolved;
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "rule", rename_all = "camelCase")]
enum Ask {
    Manifest { raw: Value },
    Provider { plugins: Value },
    Source { raw: Value, id: String },
    Outcome { raw: Value },
    Radio { raw: Value },
    Prefetch { calls: Vec<(Vec<String>, String, f64)> },
}

fn answer(ask: &Ask) -> Value {
    match ask {
        Ask::Manifest { raw } => read_plugin_music_manifest(Some(raw)).map_or(Value::Null, Value::Object),
        Ask::Provider { plugins } => find_music_provider(Some(plugins)).map_or(Value::Null, |p| p.to_json()),
        Ask::Source { raw, id } => match source_outcome(raw, id) {
            Resolved::Source(source) => json!({ "source": source }),
            Resolved::Retry(after_ms) => json!({ "retryAfterMs": crate::octave::js::number(after_ms) }),
            Resolved::Refused(reason) => json!({ "refused": reason }),
            Resolved::None => Value::Null,
        },
        Ask::Outcome { raw } => read_outcome(raw),
        Ask::Radio { raw } => read_radio_page(raw),
        Ask::Prefetch { calls } => {
            let mut memory = std::collections::HashMap::new();
            let sent: Vec<Vec<String>> = calls
                .iter()
                .map(|(ids, intent, now_ms)| fresh_prefetch(&mut memory, "demo", ids, intent, *now_ms))
                .collect();
            json!(sent)
        }
    }
}

#[test]
fn the_extension_contract_reads_as_the_typescript_does() {
    let cases = parity::load::<Ask, Value>("octave/extension.cases.json");
    assert!(cases.len() >= 60, "trop peu de cas : {}", cases.len());
    for case in cases {
        assert_eq!(answer(&case.input), case.expected, "{}", case.name);
    }
}

const MUSIC: &str = r#"{ "search": "/music/search", "resolve": "/music/resolve", "prefetch": "/music/prefetch", "played": "/music/played",
    "like": "/music/like", "pending": "/music/pending", "radio": "/music/radio", "album": "/music/album" }"#;

/// Un serveur Tentacle qui déclare la musique, avec une extension de doublure (« demo »).
pub(in crate::octave) fn host_with_extension() -> TestHost {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{ "version": "1.50.0" }"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = format!(
        r#"[{{ "pluginId": "autre", "name": "Autre", "configEnabled": true }}, {{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {MUSIC} }}]"#
    );
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, &active);
    host
}

pub(in crate::octave) fn ask(host: &TestHost, mut intent: Value, kind: &str) -> Value {
    intent["domain"] = json!("octave");
    intent["type"] = json!(kind);
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

pub(super) fn sent(host: &TestHost, path: &str) -> Vec<Value> {
    host.http
        .requests()
        .iter()
        .filter(|request| path_and_query(&request.url).starts_with(path))
        .map(|request| serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or(Value::Null))
        .collect()
}

#[test]
fn the_first_extension_that_meets_the_contract_serves_and_is_read_once() {
    let host = host_with_extension();
    let provider = ask(&host, json!({ "call": "provider" }), "extension");
    assert_eq!(
        (provider["pluginId"].as_str(), provider["name"].as_str()),
        (Some("demo"), Some("Démo"))
    );
    assert_eq!(provider["music"]["resolve"], "/music/resolve");
    ask(&host, json!({ "call": "provider" }), "extension");
    assert_eq!(host.http.count(HttpMethod::Get, "/api/plugins/active"), 1);
    // Le serveur dit qu'elle a changé : elle se relit.
    assert_eq!(
        ask(&host, json!({ "event": { "type": "music:provider" } }), "musicEvent")["handled"],
        true
    );
    ask(&host, json!({ "call": "provider" }), "extension");
    assert_eq!(host.http.count(HttpMethod::Get, "/api/plugins/active"), 2);
}

#[test]
fn without_an_extension_every_call_answers_nothing_and_never_an_error() {
    // En direct : pas de serveur Tentacle, donc pas d'extension — et aucune requête.
    let host = TestHost::with_direct_session();
    let before = host.http.requests().len();
    assert_eq!(ask(&host, json!({ "call": "provider" }), "extension"), Value::Null);
    assert_eq!(
        ask(&host, json!({ "call": "pending" }), "extension"),
        json!({ "items": [] })
    );
    let liked = ask(
        &host,
        json!({ "call": "like", "externalId": "t1", "liked": true }),
        "extension",
    );
    assert_eq!(liked, json!({ "ok": false, "reason": "unavailable", "message": null }));
    assert_eq!(
        ask(&host, json!({ "call": "radio", "externalId": "t1" }), "extension"),
        Value::Null
    );
    assert_eq!(host.http.requests().len(), before);
}

#[test]
fn gestures_views_and_the_waiting_list_go_to_the_routes_the_extension_declares() {
    let host = host_with_extension();
    host.http.handle(|request| {
        let path = path_and_query(&request.url);
        let body = match (request.method, path) {
            (HttpMethod::Post, "/api/plugins/demo/music/like") => {
                r#"{ "ok": true, "state": "pending", "operationId": "op1" }"#
            }
            (HttpMethod::Get, "/api/plugins/demo/music/pending") => {
                r#"{ "items": [{ "operationId": "op1" }, { "sans": "identifiant" }] }"#
            }
            (HttpMethod::Delete, "/api/plugins/demo/music/pending/op%201") => return Some(Ok(json_response(204, ""))),
            (HttpMethod::Delete, _) => return Some(Ok(json_response(404, ""))),
            (HttpMethod::Get, "/api/plugins/demo/music/album/a%2F1") => r#"{ "key": "ext:demo:a/1", "tracks": [] }"#,
            (HttpMethod::Get, "/api/plugins/demo/music/radio/t1?cursor=abc%3D") => {
                r#"{ "tracks": [{ "key": "ext:demo:t2" }, { "pas": "un titre" }], "cursor": "suite" }"#
            }
            _ => return None,
        };
        Some(Ok(json_response(200, body)))
    });
    let call = |intent: Value| ask(&host, intent, "extension");
    let liked = call(json!({ "call": "like", "externalId": "t1", "liked": true }));
    assert_eq!(
        liked,
        json!({ "ok": true, "state": "pending", "operationId": "op1", "jellyfinId": null })
    );
    assert_eq!(
        sent(&host, "/api/plugins/demo/music/like"),
        [json!({ "externalId": "t1", "liked": true })]
    );
    // Une route que l'extension ne déclare pas : le geste est indisponible, sans requête.
    let added = call(json!({ "call": "playlistAdd", "externalId": "t1", "playlistId": "p", "position": 0 }));
    assert_eq!(added["reason"], "unavailable");
    assert_eq!(
        call(json!({ "call": "pending" })),
        json!({ "items": [{ "operationId": "op1" }] })
    );
    assert_eq!(call(json!({ "call": "removePending", "operationId": "op 1" })), true);
    assert_eq!(call(json!({ "call": "removePending", "operationId": "absent" })), false);
    assert_eq!(call(json!({ "call": "album", "id": "a/1" }))["key"], "ext:demo:a/1");
    assert_eq!(call(json!({ "call": "artist", "id": "x" })), Value::Null);
    let radio = call(json!({ "call": "radio", "externalId": "t1", "cursor": "abc=" }));
    assert_eq!(
        radio,
        json!({ "tracks": [{ "key": "ext:demo:t2" }], "cursor": "suite" })
    );
    // Un jeton de page qui changerait l'adresse ne part pas.
    assert_eq!(
        call(json!({ "call": "radio", "externalId": "t1", "cursor": "a b" })),
        Value::Null
    );
}
