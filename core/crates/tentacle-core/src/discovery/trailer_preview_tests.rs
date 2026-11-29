//! L'aperçu au survol, éprouvé par ses règles pures et PAR LA PORTE : le
//! serveur qui déclare `trailers.preview`, ses refus (passagers ou non), un
//! serveur d'avant. La connexion directe : `tests_trailers_direct.rs`.

use serde_json::{Value, json};

use super::trailer_preview::{
    PreviewMissReason, preview_item_id_of, preview_lang_of, preview_path, read_preview, retry_in_ms,
};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

const ITEM: &str = "0123456789abcdef0123456789abcdef";

fn ask(host: &TestHost, retries: f64) -> Value {
    host.ask(
        json!({ "domain": "discovery", "type": "trailerPreview", "itemId": ITEM, "lang": "fr-FR", "retries": retries }),
    )
}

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

fn preview_body() -> Value {
    json!({
        "ytId": "dQw4w9WgXcQ", "path": "/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc",
        "mimeType": "application/vnd.apple.mpegurl", "expiresAt": 4_102_444_800_000_i64,
        "heights": [1080, 720], "qualities": [], "version": "subtitled",
    })
}

#[test]
fn identifiers_and_languages_are_read_like_the_typescript() {
    assert_eq!(preview_item_id_of(ITEM).as_deref(), Some(ITEM));
    assert_eq!(
        preview_item_id_of("01234567-89AB-CDEF-0123-456789ABCDEF").as_deref(),
        Some(ITEM)
    );
    assert_eq!(preview_item_id_of("../etc/passwd"), None);
    assert_eq!(preview_item_id_of("0123456789abcdef0123456789abcdeg"), None);
    assert_eq!(preview_lang_of("fr-CA").as_deref(), Some("fr"));
    assert_eq!(preview_lang_of("EN_us").as_deref(), Some("en"));
    assert_eq!(preview_lang_of("f"), None);
    assert_eq!(
        preview_path(ITEM, Some("fr-FR")).as_deref(),
        Some("/api/trailers/preview?itemId=0123456789abcdef0123456789abcdef&lang=fr&dm=1")
    );
    assert_eq!(preview_path("x", None), None);
}

#[test]
fn a_response_is_read_defensively() {
    let read = read_preview(&preview_body(), "https://srv.test/").expect("lisible");
    assert_eq!(
        read.stream.url,
        "https://srv.test/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc"
    );
    assert!(read.stream.hls && read.burned);
    assert_eq!(read.expires_at, 4_102_444_800_000.0);
    assert_eq!(read.heights, vec![1080.0, 720.0]);
    // Même origine (web servi par le serveur) : le chemin reste relatif.
    assert!(read_preview(&preview_body(), "").is_some_and(|read| read.stream.url.starts_with("/api/")));
    let mut foreign = preview_body();
    foreign["path"] = json!("https://googlevideo.com/x");
    assert!(read_preview(&foreign, "https://srv.test").is_none());
    let mut no_lists = preview_body();
    no_lists.as_object_mut().map(|o| o.remove("qualities"));
    assert!(read_preview(&no_lists, "https://srv.test").is_none());
}

#[test]
fn transient_refusals_retry_with_backoff_others_never() {
    assert_eq!(retry_in_ms(PreviewMissReason::RateLimited, 0.0), Some(2_000.0));
    assert_eq!(retry_in_ms(PreviewMissReason::RateLimited, 1.0), Some(4_000.0));
    assert_eq!(retry_in_ms(PreviewMissReason::RateLimited, 9.0), Some(10_000.0));
    assert_eq!(retry_in_ms(PreviewMissReason::Failed, 0.0), Some(10_000.0));
    assert_eq!(retry_in_ms(PreviewMissReason::NoTrailer, 0.0), None);
    assert_eq!(retry_in_ms(PreviewMissReason::Unavailable, 0.0), None);
}

#[test]
fn a_server_with_previews_relays_a_verified_stream() {
    let host = server(r#""trailers.preview""#);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/preview",
        200,
        &preview_body().to_string(),
    );
    let reply = ask(&host, 0.0);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["status"], "found");
    assert_eq!(
        data["stream"]["url"],
        "https://tentacle.test/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc"
    );
    assert_eq!(data["burnedSubtitles"], true);
    assert!(data["ttlMs"].as_f64().is_some_and(|ttl| ttl > 0.0));
    let urls = host.http.urls();
    assert!(
        urls.iter()
            .any(|url| url.ends_with(&format!("/api/trailers/preview?itemId={ITEM}&lang=fr&dm=1")))
    );
}

#[test]
fn a_refusal_says_whether_to_ask_again() {
    let host = server(r#""trailers.preview""#);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/preview",
        429,
        r#"{"error":"rate_limited"}"#,
    );
    let reply = ask(&host, 1.0);
    assert_eq!(reply["data"]["status"], "missing", "{reply}");
    assert_eq!(reply["data"]["reason"], "rateLimited");
    assert_eq!(reply["data"]["retryInMs"], 4_000.0);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/preview",
        404,
        r#"{"error":"no_trailer"}"#,
    );
    let reply = ask(&host, 0.0);
    assert_eq!(reply["data"]["reason"], "unavailable", "{reply}");
    assert_eq!(reply["data"]["retryInMs"], Value::Null);
}

#[test]
fn an_older_server_is_never_asked() {
    let old = server(r#""trailers.player""#);
    let reply = ask(&old, 0.0);
    assert_eq!(reply["data"]["reason"], "unsupported", "{reply}");
    assert!(!old.http.urls().iter().any(|url| url.contains("/api/trailers/preview")));
}

// ── Un titre désigné par sa clé TMDB (le `subject` d'une case de vue d'extension) ──

fn ask_title(host: &TestHost, tmdb_id: Value) -> Value {
    host.ask(json!({
        "domain": "discovery", "type": "trailerPreviewTitle",
        "tmdbId": tmdb_id, "mediaType": "movie", "lang": "fr-FR", "retries": 0,
    }))
}

#[test]
fn a_tmdb_key_is_read_like_the_typescript() {
    use super::trailer_preview_title::{TrailerPreviewMediaType as Kind, preview_title_path, preview_tmdb_id_of};
    assert_eq!(preview_tmdb_id_of(603.0), Some(603));
    assert_eq!(preview_tmdb_id_of(9_999_999_999.0), Some(9_999_999_999));
    for unreadable in [0.0, -1.0, 1.5, 1e10, f64::NAN] {
        assert_eq!(preview_tmdb_id_of(unreadable), None, "{unreadable}");
    }
    assert_eq!(
        preview_title_path(1399.0, Kind::Tv, Some("fr-CA")).as_deref(),
        Some("/api/trailers/preview?tmdbId=1399&mediaType=tv&lang=fr&dm=1")
    );
    assert_eq!(preview_title_path(0.0, Kind::Movie, None), None);
}

#[test]
fn a_server_with_previews_relays_the_preview_of_a_tmdb_title() {
    let host = server(r#""trailers.preview""#);
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/preview",
        200,
        &preview_body().to_string(),
    );
    let reply = ask_title(&host, json!(603));
    assert_eq!(reply["data"]["status"], "found", "{reply}");
    let asked = host.http.urls();
    assert!(
        asked
            .iter()
            .any(|url| url.ends_with("/api/trailers/preview?tmdbId=603&mediaType=movie&lang=fr&dm=1")),
        "{asked:?}"
    );
    // Mêmes refus que pour un titre de la bibliothèque.
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/preview",
        404,
        r#"{"error":"no_trailer"}"#,
    );
    assert_eq!(ask_title(&host, json!(603))["data"]["reason"], "unavailable");
    assert_eq!(ask_title(&host, json!(0))["code"], "invalid_tmdb_id");
}

#[test]
fn without_a_server_or_with_an_older_one_a_tmdb_title_has_no_preview() {
    let old = server(r#""trailers.player""#);
    assert_eq!(ask_title(&old, json!(603))["data"]["reason"], "unsupported");
    assert!(!old.http.urls().iter().any(|url| url.contains("/api/trailers/preview")));
    let direct = TestHost::with_direct_session();
    let reply = ask_title(&direct, json!(603));
    assert_eq!(reply["data"]["reason"], "unsupported", "{reply}");
    assert!(
        !direct
            .http
            .urls()
            .iter()
            .any(|url| url.contains("tmdb") || url.contains("603"))
    );
}
