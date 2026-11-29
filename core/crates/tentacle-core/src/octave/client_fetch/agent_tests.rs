//! L'agent des requêtes déléguées, sur des doublures : le canal de l'appareil,
//! le manifeste relu par le cœur, l'exécution, la réponse rendue au serveur.

use serde_json::{Value, json};

use crate::host::testing::{TestHost, json_response};
use crate::host::{HttpMethod, HttpResponse, TransportError};

const ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";
const MANIFESTS: &str = r#"[{"pluginId":"demo","clientFetch":{"hosts":["music.example.com","www.example.com"],"mediaHosts":["*.media.example.net"]}}]"#;

fn switch(host: &TestHost, enabled: bool) -> Value {
    let told = host.ask(json!({ "domain": "octave", "type": "extension", "call": "clientFetch",
        "enabled": enabled, "directStreams": true }));
    host.settle();
    told
}

/// Un serveur Tentacle qui accepte le jeton, ses extensions, la route des réponses ; l'agent allumé ou non.
fn started(enabled: bool) -> TestHost {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, MANIFESTS);
    host.http
        .json(HttpMethod::Post, &format!("/api/client-fetch/{ID}"), 200, "{}");
    let told = switch(&host, enabled);
    assert_eq!(told["data"]["enabled"], enabled, "{told}");
    host
}

fn push(host: &TestHost, request: Value) {
    let job = json!({ "type": "plugin:clientFetch", "id": ID, "pluginId": "demo", "request": request });
    host.sockets
        .last()
        .expect("canal ouvert")
        .server_sends(&job.to_string());
    host.settle();
}

/// La réponse rendue au serveur, s'il y en a une.
fn reply(host: &TestHost) -> Option<Value> {
    host.http
        .requests()
        .iter()
        .rev()
        .find(|request| request.url.ends_with(&format!("/api/client-fetch/{ID}")))
        .map(|request| serde_json::from_slice(request.body.as_deref().unwrap_or(b"null")).unwrap())
}

fn redirect(location: &str) -> HttpResponse {
    HttpResponse {
        status: 302,
        headers: vec![("location".to_owned(), location.to_owned())],
        body: Vec::new(),
    }
}

#[test]
fn a_permitted_request_runs_from_the_device_and_its_answer_goes_back() {
    let host = started(true);
    host.http
        .json(HttpMethod::Post, "/youtubei/v1/search", 200, r#"{"hits":1}"#);
    push(
        &host,
        json!({ "method": "POST", "url": "https://music.example.com/youtubei/v1/search",
        "headers": { "Content-Type": "application/json" }, "body": "{}" }),
    );
    let told = reply(&host).expect("une réponse");
    assert_eq!(told["ok"], true, "{told}");
    assert_eq!(told["response"]["status"], 200);
    assert_eq!(told["response"]["url"], "https://music.example.com/youtubei/v1/search");
    assert_eq!(told["response"]["body"], r#"{"hits":1}"#);
    assert_eq!(told["response"]["headers"]["content-type"], "application/json");
    // Ni cookie ni en-tête de Tentacle vers l'hôte tiers : ceux de l'extension, seuls.
    let sent = host
        .http
        .requests()
        .into_iter()
        .find(|request| request.url.contains("music.example.com"))
        .unwrap();
    assert_eq!(
        sent.headers,
        vec![("Content-Type".to_owned(), "application/json".to_owned())]
    );
    assert!(!sent.follow_redirects, "le cœur suit lui-même les redirections");
}

#[test]
fn an_undeclared_host_is_refused_without_a_request() {
    let host = started(true);
    push(&host, json!({ "method": "GET", "url": "https://evil.example.org/x" }));
    assert_eq!(reply(&host), Some(json!({ "ok": false, "reason": "refused" })));
    assert!(host.http.urls().iter().all(|url| !url.contains("evil.example.org")));
}

#[test]
fn each_redirection_is_judged_again_against_the_declared_hosts() {
    let host = started(true);
    host.http
        .answer(HttpMethod::Get, "/a", Ok(redirect("https://www.example.com/b")));
    host.http.json(HttpMethod::Get, "/b", 200, "{}");
    push(&host, json!({ "method": "GET", "url": "https://music.example.com/a" }));
    let told = reply(&host).unwrap();
    assert_eq!(told["response"]["url"], "https://www.example.com/b", "{told}");

    let host = started(true);
    host.http
        .answer(HttpMethod::Get, "/a", Ok(redirect("https://evil.example.org/steal")));
    push(&host, json!({ "method": "GET", "url": "https://music.example.com/a" }));
    assert_eq!(reply(&host), Some(json!({ "ok": false, "reason": "refused" })));
    assert!(host.http.urls().iter().all(|url| !url.contains("evil.example.org")));
}

#[test]
fn a_post_redirected_by_a_303_goes_on_as_a_get_without_its_body() {
    let host = started(true);
    let mut see_other = redirect("/c");
    see_other.status = 303;
    host.http.answer(HttpMethod::Post, "/a", Ok(see_other));
    host.http.json(HttpMethod::Get, "/c", 200, "{}");
    push(
        &host,
        json!({ "method": "POST", "url": "https://music.example.com/a", "body": "x" }),
    );
    assert_eq!(reply(&host).unwrap()["response"]["url"], "https://music.example.com/c");
    let last = host
        .http
        .requests()
        .into_iter()
        .find(|request| request.url.ends_with("/c"))
        .unwrap();
    assert_eq!((last.method, last.body), (HttpMethod::Get, None));
}

#[test]
fn a_body_over_its_bound_is_too_large() {
    let host = started(true);
    host.http
        .answer(HttpMethod::Get, "/big", Ok(json_response(200, &"a".repeat(2048))));
    push(
        &host,
        json!({ "method": "GET", "url": "https://music.example.com/big", "maxBytes": 1024 }),
    );
    assert_eq!(reply(&host), Some(json!({ "ok": false, "reason": "tooLarge" })));
}

/// S-16 : chaque requête (redirections comprises) part avec SA borne, et un transport qui a
/// cessé de lire à cette borne vaut « trop gros » — pas une panne de réseau.
#[test]
fn every_hop_carries_its_own_bound_and_a_cut_read_is_too_large() {
    let host = started(true);
    host.http.answer(HttpMethod::Get, "/a", Ok(redirect("/b")));
    host.http.fail(HttpMethod::Get, "/b", TransportError::TooLarge);
    push(
        &host,
        json!({ "method": "GET", "url": "https://music.example.com/a", "maxBytes": 1024 }),
    );
    assert_eq!(reply(&host), Some(json!({ "ok": false, "reason": "tooLarge" })));
    let bounds: Vec<Option<usize>> = host
        .http
        .requests()
        .iter()
        .filter(|request| request.url.starts_with("https://music.example.com/"))
        .map(|request| request.max_response_bytes)
        .collect();
    assert_eq!(bounds, vec![Some(1024), Some(1024)]);
}

#[test]
fn switched_off_the_device_neither_answers_nor_announces_itself() {
    let host = started(true);
    switch(&host, false);
    push(&host, json!({ "method": "GET", "url": "https://music.example.com/a" }));
    assert_eq!(reply(&host), None);

    let host = started(false);
    assert!(
        host.sockets.last().is_none(),
        "éteint : le canal n'est pas ouvert pour lui"
    );
}

#[test]
fn a_badly_shaped_job_is_ignored() {
    let host = started(true);
    let job = json!({ "type": "plugin:clientFetch", "id": "pas-un-identifiant", "pluginId": "demo",
        "request": { "method": "GET", "url": "https://music.example.com/a" } });
    host.sockets.last().unwrap().server_sends(&job.to_string());
    host.settle();
    assert!(host.http.urls().iter().all(|url| !url.contains("/api/client-fetch/")));
}

#[test]
fn the_engine_reads_the_direct_stream_once_the_agent_knows_the_manifests() {
    use super::agent::{adopt_direct, announcing};
    use crate::octave::player::model::EngineCommand;
    let host = started(true);
    let context = host.context();
    assert!(announcing(&context));
    let source = json!({ "url": "https://tentacle.example/api/plugins/demo/music/stream/x", "origin": "plugin",
        "direct": { "url": "https://r1.media.example.net/v", "expiresAt": null } });
    let swap = |source: &Value| EngineCommand::SwapSource {
        track_key: "ext:demo:x".to_owned(),
        source: source.clone(),
    };
    let EngineCommand::SwapSource { source: adopted, .. } = adopt_direct(&context, swap(&source)) else {
        panic!()
    };
    assert_eq!(adopted["open"], "direct", "{adopted}");
    assert_eq!(adopted["url"], "https://r1.media.example.net/v");
    assert_eq!(
        adopted["fallbackUrl"],
        "https://tentacle.example/api/plugins/demo/music/stream/x?direct=failed"
    );
    // Éteint : l'ordre part tel quel, l'hôte décide encore seul.
    switch(&host, false);
    assert!(!announcing(&context));
    let EngineCommand::SwapSource { source: untouched, .. } = adopt_direct(&context, swap(&source)) else {
        panic!()
    };
    assert_eq!(untouched, source);
}
