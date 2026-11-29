//! La préparation des aperçus et le départ d'un aperçu, éprouvés PAR LA PORTE : le serveur qui
//! déclare `trailers.previewWarm` reçoit les titres à l'écran (lisibles, sans doublon, avec
//! `dailymotion`), ses aperçus prêts reviennent sous la forme du survol ; un serveur d'avant et la
//! connexion directe ne sont jamais sollicités.

use serde_json::{Value, json};

use super::trailer_preview_warm::{warm_body, warm_subjects};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const A: &str = "0123456789abcdef0123456789abcdef";
const B: &str = "fedcba9876543210fedcba9876543210";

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

fn warm(host: &TestHost, ids: &[&str]) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "trailerPreviewWarm", "itemIds": ids, "lang": "fr-FR" }))
}

fn ready_body() -> String {
    json!({
        "queued": 1,
        "ready": [{
            "subject": { "itemId": A },
            "preview": {
                "ytId": "dQw4w9WgXcQ", "path": "/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc",
                "mimeType": "application/vnd.apple.mpegurl", "expiresAt": 4_102_444_800_000_i64,
                "heights": [1080, 720, 360], "qualities": [],
            },
        }, { "subject": { "itemId": "../x" }, "preview": {} }],
    })
    .to_string()
}

#[test]
fn subjects_are_readable_unique_and_forty_at_most() {
    let many: Vec<String> = (0..50).map(|n| format!("{n:032x}")).collect();
    assert_eq!(warm_subjects(&many).len(), 40);
    let mixed = [A.to_owned(), "x".to_owned(), A.to_owned(), B.to_owned()];
    assert_eq!(warm_subjects(&mixed), vec![A.to_owned(), B.to_owned()]);
    let body = warm_body(&[A.to_owned()], Some("fr-CA"));
    assert_eq!(
        body,
        json!({ "subjects": [{ "itemId": A }], "dailymotion": true, "lang": "fr" })
    );
}

#[test]
fn a_server_that_warms_gets_the_titles_and_gives_back_the_ready_ones() {
    let host = server(r#""trailers.preview","trailers.previewWarm""#);
    host.http
        .json(HttpMethod::Post, "/api/trailers/preview/warm", 200, &ready_body());
    let reply = warm(&host, &[A, B, A, "x"]);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["answered"], true);
    let ready = data["ready"].as_array().expect("liste");
    assert_eq!(ready.len(), 1, "l'entrée illisible est écartée");
    assert_eq!(ready[0]["itemId"], A);
    assert_eq!(ready[0]["outcome"]["status"], "found");
    assert_eq!(ready[0]["outcome"]["heights"], json!([1080.0, 720.0, 360.0]));
    let sent = host.http.last().expect("une demande");
    let body: Value = serde_json::from_slice(&sent.body.unwrap_or_default()).expect("JSON");
    assert_eq!(body["subjects"], json!([{ "itemId": A }, { "itemId": B }]));
    assert_eq!(body["dailymotion"], true);
}

#[test]
fn a_refusal_says_not_answered_and_an_older_server_is_never_asked() {
    let host = server(r#""trailers.preview","trailers.previewWarm""#);
    host.http.json(
        HttpMethod::Post,
        "/api/trailers/preview/warm",
        429,
        r#"{"error":"rate_limited"}"#,
    );
    assert_eq!(warm(&host, &[A])["data"]["answered"], false);
    let old = server(r#""trailers.preview""#);
    assert_eq!(warm(&old, &[A])["data"]["answered"], false);
    assert_eq!(old.http.count(HttpMethod::Post, "/api/trailers/preview/warm"), 0);
    let direct = TestHost::with_direct_session();
    assert_eq!(warm(&direct, &[A])["data"]["answered"], false);
}

#[test]
fn the_start_of_a_preview_is_the_fixed_height_master() {
    let host = TestHost::with_server_session();
    let reply = host.ask(json!({
        "domain": "discovery", "type": "previewStart",
        "stream": { "url": "https://srv.test/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc", "hls": true },
        "heights": [1080, 720, 360], "width": 415.0, "height": 233.0, "scale": 2.0,
    }));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(
        reply["data"]["url"],
        "https://srv.test/api/trailers/hls/dQw4w9WgXcQ/master-720.m3u8?t=abc"
    );
}
