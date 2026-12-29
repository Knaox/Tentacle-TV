//! La séance de bandes-annonces : la file, le flux et ses sous-titres par la porte ; la suite d'un échec, les choix.

use serde_json::{Value, json};

use super::trailer_dailymotion::dailymotion_master;
use super::trailer_step::{TrailerPlace, TrailerStep, ended_step, failure_step};
use super::trailer_stream::RelayedPlayback;
use super::trailer_subtitles::{SUBTITLE_KEY, TrailerSubtitle, offered_subtitle, read_subtitles, start_subtitle};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

fn track(lang: &str, auto: bool) -> TrailerSubtitle {
    TrailerSubtitle {
        lang: lang.to_owned(),
        label: lang.to_owned(),
        auto,
        url: String::new(),
    }
}

fn server() -> TestHost {
    let host = TestHost::with_server_session();
    let config = r#"{"version":"1.61.0","capabilities":["trailers.catalog","trailers.player"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

fn ask(host: &TestHost, mut intent: Value) -> Value {
    intent["domain"] = json!("discovery");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

const CATALOG: &str = r#"{ "complete": true, "language": "fr", "entries": [
  { "scope": { "kind": "movie" }, "playback": { "kind": "jellyfin", "itemId": "0123456789abcdef0123456789abcdef" },
    "name": "Locale", "version": "localized", "type": "trailer", "source": "local" },
  { "scope": { "kind": "movie" }, "playback": { "kind": "dailymotion", "videoId": "x8abcde" },
    "name": "VF", "version": "localized", "type": "trailer", "source": "allocine" },
  { "scope": { "kind": "movie" }, "playback": { "kind": "youtube", "ytId": "aaaaaaaaaaa" },
    "name": "VO", "version": "original", "type": "trailer", "source": "tmdb" }] }"#;

#[test]
fn the_show_plays_the_catalog_from_the_touched_trailer_without_the_library_files() {
    let host = server();
    host.http.json(HttpMethod::Get, "/api/trailers/catalog", 200, CATALOG);
    let target = json!({ "kind": "item", "itemId": "0123456789abcdef0123456789abcdef" });
    let show = ask(
        &host,
        json!({ "type": "trailerShow", "target": target, "start": "yt:aaaaaaaaaaa", "lang": "fr" }),
    );
    let keys: Vec<&str> = show["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["dm:x8abcde", "yt:aaaaaaaaaaa"]);
    assert_eq!(
        (show["start"].as_u64(), show["language"].as_str()),
        (Some(1), Some("fr"))
    );
    assert_eq!(show["entries"][0]["origin"], "allocine");
    let title = json!({ "kind": "title", "tmdbId": 1399, "mediaType": "tv", "season": 2 });
    ask(&host, json!({ "type": "trailerShow", "target": title, "lang": "fr" }));
    let urls = host.http.urls();
    assert!(
        urls.last()
            .unwrap()
            .ends_with("/api/trailers/catalog?tmdbId=1399&mediaType=tv&season=2&lang=fr"),
        "{urls:?}"
    );
}

#[test]
fn a_video_opens_with_its_subtitles_and_the_kept_choice_wins() {
    let host = server();
    let body = r#"{ "path": "/api/trailers/hls/a.m3u8", "mimeType": "application/vnd.apple.mpegurl", "language": "fr-FR",
      "audio": { "content": "original", "lang": "en" }, "subtitles": [
        { "lang": "en", "label": "English", "path": "/api/trailers/subs/en.vtt" },
        { "lang": "fr", "label": "French", "path": "/api/trailers/subs/fr.vtt" },
        { "lang": "de", "path": "https://ailleurs.test/de.vtt" }] }"#;
    host.http.json(HttpMethod::Get, "/api/trailers/resolve", 200, body);
    let open = json!({ "type": "trailerOpen", "playback": { "kind": "youtube", "ytId": "aaaaaaaaaaa" }, "version": "localized",
        "language": "fr", "place": { "index": 0, "count": 2 } });
    let step = ask(&host, open.clone());
    assert_eq!(step["step"], "play");
    assert_eq!(step["stream"]["url"], "https://tentacle.test/api/trailers/hls/a.m3u8");
    assert_eq!(
        step["version"], "original",
        "le doublage par IA écarté, elle ne se dit plus VF"
    );
    assert_eq!(
        step["subtitles"].as_array().map(Vec::len),
        Some(2),
        "un sous-titre hors du relais est écarté"
    );
    assert_eq!(
        (step["subtitle"].as_str(), step["offered"].as_str()),
        (Some("fr"), Some("fr"))
    );

    ask(&host, json!({ "type": "trailerSubtitle", "lang": null }));
    assert_eq!(
        host.platform.item(&format!("{SUBTITLE_KEY}{TEST_USER_ID}")).as_deref(),
        Some("off")
    );
    assert_eq!(ask(&host, open)["subtitle"], Value::Null, "« Désactivés » se retient");
}

#[test]
fn a_failure_moves_on_then_leaves_youtube_to_its_app() {
    let host = server();
    host.http.json(
        HttpMethod::Get,
        "/api/trailers/resolve",
        409,
        r#"{ "fallback": "embed" }"#,
    );
    let youtube = json!({ "kind": "youtube", "ytId": "aaaaaaaaaaa" });
    let step = ask(
        &host,
        json!({ "type": "trailerOpen", "playback": youtube, "place": { "index": 0, "count": 3 } }),
    );
    assert_eq!(
        (step["step"].as_str(), step["url"].as_str()),
        (Some("outside"), Some("https://www.youtube.com/watch?v=aaaaaaaaaaa"))
    );
    let failed = |playback: &Value, index: usize| json!({ "type": "trailerFailed", "playback": playback, "ms": 15000, "reason": "aucune image", "place": { "index": index, "count": 2 } });
    assert_eq!(ask(&host, failed(&youtube, 0))["step"], "next");
    assert_eq!(
        host.http.count(HttpMethod::Post, "/api/trailers/report"),
        1,
        "l'échec est dit au serveur"
    );
    let last = RelayedPlayback::Dailymotion {
        video_id: "x8abcde".to_owned(),
    };
    assert_eq!(
        failure_step(&last, TrailerPlace { index: 1, count: 2 }, true),
        TrailerStep::Close,
        "Dailymotion n'a pas de repli"
    );
}

#[test]
fn the_first_subtitle_is_the_server_language_never_the_speech_recognition() {
    let offered = [track("en", false), track("fr-CA", false), track("fr", true)];
    assert_eq!(
        start_subtitle(&offered, None, Some("fr-FR"), Some("original")).as_deref(),
        Some("fr-CA")
    );
    assert_eq!(
        start_subtitle(&offered, None, Some("fr"), Some("localized")),
        None,
        "déjà dans cette langue"
    );
    assert_eq!(start_subtitle(&offered, None, None, None), None);
    assert_eq!(start_subtitle(&offered[2..], None, Some("fr"), None), None);
    assert_eq!(
        start_subtitle(&offered, Some("en"), Some("fr"), None).as_deref(),
        Some("en")
    );
    assert_eq!(
        start_subtitle(&offered, Some("de"), Some("fr"), None),
        None,
        "une langue absente : rien, jamais une autre"
    );
    assert_eq!(offered_subtitle(&offered, Some("de")).as_deref(), Some("en"));
    assert_eq!(offered_subtitle(&[], Some("fr")), None);
}

#[test]
fn only_the_master_without_advertising_is_read_from_dailymotion() {
    let list = |url: &str| json!({ "qualities": { "auto": [{ "type": "application/x-mpegURL", "url": url }] } });
    assert!(dailymotion_master(&list("https://cdndirector.dailymotion.com/a.m3u8")).is_some());
    assert_eq!(dailymotion_master(&list("https://ailleurs.test/a.m3u8")), None);
    let mut locked = list("https://cdndirector.dailymotion.com/a.m3u8");
    locked["is_password_protected"] = json!(true);
    assert_eq!(dailymotion_master(&locked), None);
    assert_eq!(dailymotion_master(&json!({ "error": { "code": "DM001" } })), None);
    assert!(read_subtitles(&json!({}), "https://tentacle.test").is_empty());
}

#[test]
fn a_finished_trailer_leads_to_the_next_and_the_last_one_closes() {
    let ended = |index| ended_step(TrailerPlace { index, count: 2 });
    assert_eq!((ended(0), ended(1)), (TrailerStep::Next, TrailerStep::Close));
}
