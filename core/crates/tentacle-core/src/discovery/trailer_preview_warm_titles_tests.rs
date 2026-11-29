//! La préparation des aperçus de titres TMDB (les cases d'extension), éprouvée PAR LA PORTE : le
//! serveur qui déclare `trailers.previewWarm` reçoit les sujets `{ tmdbId, mediaType }` lisibles,
//! sans doublon ; ses aperçus prêts reviennent sous la clé du `subject` ; un serveur d'avant et la
//! connexion directe ne sont jamais sollicités.

use serde_json::{Value, json};

use super::trailer_preview_title::TrailerPreviewMediaType;
use super::trailer_preview_warm_titles::{WarmTitle, warm_title_of, warm_titles, warm_titles_body};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn server(capabilities: &str) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &format!(r#"{{"version":"1.51.0","capabilities":[{capabilities}]}}"#),
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

fn warm(host: &TestHost, keys: &[&str]) -> Value {
    host.ask(json!({ "domain": "discovery", "type": "trailerPreviewWarmTitles", "titles": keys, "lang": "fr-FR" }))
}

fn ready_body() -> String {
    json!({
        "queued": 2,
        "ready": [{
            "subject": { "tmdbId": 603, "mediaType": "movie" },
            "preview": {
                "ytId": "", "source": { "kind": "dailymotion", "videoId": "xbx6ubq" },
                "path": "/api/trailers/hls/dm%3Axbx6ubq/master.m3u8?t=abc",
                "mimeType": "application/vnd.apple.mpegurl", "expiresAt": 4_102_444_800_000_i64,
                "heights": [1080, 720, 480], "qualities": [],
            },
        }, { "subject": { "tmdbId": 0, "mediaType": "movie" }, "preview": {} },
           { "subject": { "itemId": "0123456789abcdef0123456789abcdef" }, "preview": {} }],
    })
    .to_string()
}

#[test]
fn a_subject_key_is_read_like_the_server_reads_it() {
    let movie = warm_title_of("movie:603").expect("lisible");
    assert_eq!(
        movie,
        WarmTitle {
            tmdb_id: 603,
            media_type: TrailerPreviewMediaType::Movie
        }
    );
    assert_eq!(movie.key(), "movie:603");
    assert_eq!(warm_title_of("tv:1399").map(WarmTitle::key).as_deref(), Some("tv:1399"));
    for key in [
        "",
        "603",
        "movie:",
        "movie:0",
        "movie:0603",
        "movie:6.3",
        "movie:-3",
        "movie:12345678901",
        "person:31",
    ] {
        assert_eq!(warm_title_of(key), None, "{key}");
    }
}

#[test]
fn titles_are_readable_unique_and_forty_at_most() {
    let many: Vec<String> = (1..=50).map(|n| format!("movie:{n}")).collect();
    assert_eq!(warm_titles(&many).len(), 40);
    let mixed = ["tv:1399", "x", "tv:1399", "movie:603"].map(str::to_owned);
    assert_eq!(
        warm_titles(&mixed).iter().map(|t| t.key()).collect::<Vec<_>>(),
        ["tv:1399", "movie:603"]
    );
    assert_eq!(
        warm_titles_body(&warm_titles(&mixed), Some("fr-CA")),
        json!({
            "subjects": [{ "tmdbId": 1399, "mediaType": "tv" }, { "tmdbId": 603, "mediaType": "movie" }],
            "dailymotion": true, "lang": "fr",
        })
    );
}

#[test]
fn a_server_that_warms_gets_the_tmdb_subjects_and_gives_back_the_ready_ones_by_key() {
    let host = server(r#""trailers.preview","trailers.previewWarm""#);
    host.http
        .json(HttpMethod::Post, "/api/trailers/preview/warm", 200, &ready_body());
    let reply = warm(&host, &["movie:603", "tv:1399", "movie:603", "x"]);
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["answered"], true);
    let ready = data["ready"].as_array().expect("liste");
    assert_eq!(
        ready.len(),
        1,
        "les entrées illisibles (et un titre Jellyfin) sont écartées"
    );
    assert_eq!(ready[0]["itemId"], "movie:603");
    assert_eq!(ready[0]["outcome"]["status"], "found");
    let sent = host.http.last().expect("une demande");
    let body: Value = serde_json::from_slice(&sent.body.unwrap_or_default()).expect("JSON");
    assert_eq!(
        body["subjects"],
        json!([{ "tmdbId": 603, "mediaType": "movie" }, { "tmdbId": 1399, "mediaType": "tv" }])
    );
    assert_eq!(body["dailymotion"], true);
}

#[test]
fn nothing_readable_asks_nothing_and_an_older_server_or_direct_is_never_asked() {
    let host = server(r#""trailers.preview","trailers.previewWarm""#);
    assert_eq!(warm(&host, &["x", "movie:0"])["data"]["answered"], true);
    assert_eq!(host.http.count(HttpMethod::Post, "/api/trailers/preview/warm"), 0);
    let old = server(r#""trailers.preview""#);
    assert_eq!(warm(&old, &["movie:603"])["data"]["answered"], false);
    assert_eq!(old.http.count(HttpMethod::Post, "/api/trailers/preview/warm"), 0);
    let direct = TestHost::with_direct_session();
    assert_eq!(warm(&direct, &["movie:603"])["data"]["answered"], false);
}
