//! Les bandes-annonces d'une fiche, éprouvées PAR LA PORTE : le catalogue du
//! serveur (capacité `trailers.catalog`) et la première entrée lisible, la
//! locale seule face à un serveur d'avant, et la parité des règles pures avec
//! le TypeScript. La connexion directe : `tests_trailers_direct.rs`.

use serde_json::{Value, json};

use crate::extensions::testing::assert_door_parity;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

const ITEM: &str = "0123456789abcdef0123456789abcdef";
const TRAILER: &str = "fedcba9876543210fedcba9876543210";

fn ask(host: &TestHost, playable: Value) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "ficheTrailers", "itemId": ITEM, "lang": "fr-FR", "playable": playable }))
}

/// Un serveur qui déclare (ou non) le catalogue.
fn server(capabilities: &str) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &format!(r#"{{"version":"1.50.0","capabilities":[{capabilities}]}}"#),
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

fn catalog_urls(host: &TestHost) -> Vec<String> {
    host.http
        .urls()
        .into_iter()
        .filter(|url| url.contains("/api/trailers/catalog"))
        .collect()
}

#[test]
fn pure_rules_answer_like_the_typescript() {
    assert_door_parity("discovery", "trailerCatalogRead", 60);
    assert_door_parity("discovery", "trailerCatalogPath", 15);
    assert_door_parity("discovery", "trailerStreamRead", 30);
}

#[test]
fn a_server_with_the_catalog_serves_the_first_entry_the_platform_can_play() {
    let host = server(r#""trailers.catalog""#);
    let body = json!({
        "entries": [
            { "scope": { "kind": "movie" }, "playback": { "kind": "dailymotion", "videoId": "x8abc12" }, "name": "Bande-annonce VF", "version": "localized", "type": "trailer", "source": "allocine" },
            { "scope": { "kind": "movie" }, "playback": { "kind": "youtube", "ytId": "dQw4w9WgXcQ" }, "name": "Official Trailer", "version": "original", "type": "trailer", "source": "tmdb" },
        ],
        "complete": true,
        "language": "fr",
    });
    host.http
        .json(HttpMethod::Get, "/api/trailers/catalog", 200, &body.to_string());
    // Le web : le lecteur officiel de YouTube — Dailymotion (le relais) n'est pas à lui.
    let reply = ask(&host, json!(["local", "youtube"]));
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["catalog"], true);
    assert_eq!(data["language"], "fr");
    assert_eq!(data["entries"].as_array().map(Vec::len), Some(2));
    assert_eq!(data["target"]["kind"], "remote");
    assert_eq!(
        data["target"]["trailer"]["Url"],
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );
    assert_eq!(data["remote"][0]["Name"], "Official Trailer");
    // La demande : l'identifiant court, la langue principale — rien d'autre.
    assert_eq!(
        catalog_urls(&host),
        [format!(
            "https://tentacle.test/api/trailers/catalog?itemId={ITEM}&lang=fr"
        )]
    );
    // Une plateforme qui a le lecteur complet prend la PREMIÈRE entrée, par le relais.
    host.http
        .json(HttpMethod::Get, "/api/trailers/catalog", 200, &body.to_string());
    let relayed = ask(&host, json!(["local", "youtube", "dailymotion"]));
    assert_eq!(relayed["data"]["target"]["kind"], "relay");
    assert_eq!(relayed["data"]["target"]["entry"]["playback"]["videoId"], "x8abc12");
}

#[test]
fn a_local_trailer_not_yet_in_the_catalog_still_gets_its_button() {
    let host = server(r#""trailers.catalog""#);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/catalog",
        200,
        r#"{"entries":[],"complete":false}"#,
    );
    host.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Items/{ITEM}/LocalTrailers"),
        200,
        &json!([{ "Id": TRAILER, "Name": "Bande-annonce" }]).to_string(),
    );
    let reply = ask(&host, json!(["local", "youtube"]));
    assert_eq!(reply["data"]["complete"], false, "{reply}");
    assert_eq!(reply["data"]["target"], json!({ "kind": "local", "itemId": TRAILER }));
}

#[test]
fn without_the_catalog_only_the_library_trailer_counts_and_nothing_is_asked_of_the_server() {
    // Un serveur d'avant : la capacité n'est pas déclarée.
    let old = server(r#""trailers.player""#);
    old.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Items/{ITEM}/LocalTrailers"),
        200,
        "[]",
    );
    let reply = ask(&old, json!(["local", "youtube", "dailymotion"]));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["catalog"], false);
    assert_eq!(reply["data"]["target"], Value::Null);
    assert!(catalog_urls(&old).is_empty());
}

#[test]
fn an_unreadable_identifier_or_a_failing_server_is_never_an_address_or_a_crash() {
    let host = server(r#""trailers.catalog""#);
    let refused = host
        .ask(json!({ "domain": "discovery", "type": "ficheTrailers", "itemId": "../admin", "playable": ["local"] }));
    assert_eq!(refused["status"], "refused", "{refused}");
    assert_eq!(refused["code"], "invalid_item_id");
    assert!(host.http.urls().iter().all(|url| !url.contains("admin")));
    // Le serveur en panne : comme sans catalogue (la locale, sinon rien).
    host.http
        .json(HttpMethod::Get, "/api/trailers/catalog", 500, r#"{"error":"boom"}"#);
    host.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Items/{ITEM}/LocalTrailers"),
        200,
        "[]",
    );
    let reply = ask(&host, json!(["local", "youtube"]));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["catalog"], false);
    assert_eq!(reply["data"]["target"], Value::Null);
}

fn stream(host: &TestHost, playback: Value) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "trailerStream", "playback": playback }))
}

#[test]
fn an_online_trailer_is_played_through_the_relay_of_the_server_never_from_its_provider() {
    let host = server(r#""trailers.catalog","trailers.player""#);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/resolve",
        200,
        r#"{"path":"/api/trailers/media/abc/master.m3u8","mimeType":"application/vnd.apple.mpegurl"}"#,
    );
    let reply = stream(&host, json!({ "kind": "dailymotion", "videoId": "x8abc12" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["status"], "ready");
    assert_eq!(
        reply["data"]["stream"],
        json!({ "url": "https://tentacle.test/api/trailers/media/abc/master.m3u8", "hls": true })
    );
    assert!(
        host.http
            .urls()
            .iter()
            .any(|url| url == "https://tentacle.test/api/trailers/resolve?dmId=x8abc12")
    );
    // Le serveur demande le lecteur officiel (409), n'a pas la vidéo (404), tombe (500).
    for (status, expected) in [(409, "embed"), (404, "unavailable"), (500, "failed")] {
        host.http.json(
            HttpMethod::Get,
            "/api/trailers/resolve",
            status,
            r#"{"fallback":"embed"}"#,
        );
        let reply = stream(&host, json!({ "kind": "youtube", "ytId": "dQw4w9WgXcQ" }));
        assert_eq!(reply["data"]["status"], expected, "{status} : {reply}");
    }
}

#[test]
fn without_the_relay_nothing_is_asked_and_a_forged_identifier_never_reaches_an_address() {
    let old = server(r#""trailers.catalog""#);
    let reply = stream(&old, json!({ "kind": "youtube", "ytId": "dQw4w9WgXcQ" }));
    assert_eq!(reply["data"]["status"], "unavailable", "{reply}");
    assert!(old.http.urls().iter().all(|url| !url.contains("/api/trailers/resolve")));

    let host = server(r#""trailers.player""#);
    let refused = stream(&host, json!({ "kind": "youtube", "ytId": "x&dmId=autre" }));
    assert_eq!(refused["status"], "refused", "{refused}");
    assert_eq!(refused["code"], "invalid_item_id");
    assert!(
        host.http
            .urls()
            .iter()
            .all(|url| !url.contains("/api/trailers/resolve"))
    );
}
