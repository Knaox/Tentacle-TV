//! La lecture EN DIRECT, par la porte, contre le Jellyfin jetable du banc : les PASSAGES (greffons Jellyfin :
//! Intro 5-20,9 s et Outro 75-90 s sur « Banc Passages », rien sur Breaking Bad), l'adresse de flux en lecture
//! directe (« Charge », MP4 H.264/AAC), et les rapports de lecture relus chez Jellyfin (position de reprise).
//! Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn items(value: &Value) -> Vec<Value> {
    value
        .get("Items")
        .or(value.get("items"))
        .and_then(Value::as_array)
        .or(value.as_array())
        .cloned()
        .unwrap_or_default()
}

/// Un élément par son nom exact, cherché par Jellyfin au nom du compte (vérification hors moteur).
fn find(banc: &live::Banc, kind: &str, name: &str) -> Value {
    let url = format!(
        "{}/Items?userId={}&Recursive=true&IncludeItemTypes={kind}&searchTerm={}&Fields=MediaSources",
        banc.jellyfin,
        banc.user_id,
        name.replace(' ', "%20")
    );
    items(&http::get(&url, Some(&banc.token)).json())
        .into_iter()
        .find(|item| item["Name"] == name)
        .unwrap_or_else(|| panic!("{kind} « {name} » absent du banc"))
}

fn segments(item_id: &str) -> Vec<Value> {
    let answer = live::ok(&json!({ "domain": "playback", "type": "loadSegments", "itemId": item_id }));
    answer["segments"].as_array().cloned().unwrap_or_default()
}

#[test]
fn direct_playback_reads_segments_streams_and_reports() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("playback", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);

    // 1. Passages : ceux du greffon pour l'épisode, aucun pour le témoin.
    let episode = find(&banc, "Episode", "Banc Passages - S01E01");
    let found = segments(episode["Id"].as_str().expect("id"));
    for segment in &found {
        live::report(&format!(
            "passage {} {}-{} ms (source {})",
            segment["type"], segment["startMs"], segment["endMs"], segment["source"]
        ));
    }
    let intro = found
        .iter()
        .find(|s| s["type"].as_str().is_some_and(|t| t.eq_ignore_ascii_case("intro")));
    let intro = intro.expect("l'intro du greffon");
    assert!(
        (4_500.0..=5_500.0).contains(&intro["startMs"].as_f64().unwrap_or(0.0)),
        "intro vers 5 s : {intro}"
    );
    assert!(
        found.iter().any(|s| s["type"]
            .as_str()
            .is_some_and(|t| ["outro", "credits"].contains(&t.to_lowercase().as_str()))),
        "le générique du greffon : {found:?}"
    );
    let series = find(&banc, "Series", "Breaking Bad");
    let shows = format!(
        "{}/Shows/{}/Episodes?userId={}",
        banc.jellyfin,
        series["Id"].as_str().expect("id"),
        banc.user_id
    );
    let plain = items(&http::get(&shows, Some(&banc.token)).json())
        .into_iter()
        .next()
        .expect("un épisode témoin");
    let none = segments(plain["Id"].as_str().expect("id"));
    live::report(&format!("témoin sans passage : {} segment(s)", none.len()));
    assert!(none.is_empty(), "le témoin n'a pas de passage");

    // 2. L'adresse de flux en lecture directe, fabriquée par le moteur, et ce qu'elle sert.
    let movie = find(&banc, "Movie", "Charge");
    let movie_id = movie["Id"].as_str().expect("id").to_owned();
    let source_id = movie["MediaSources"][0]["Id"].as_str().expect("source").to_owned();
    let built = live::ok(&json!({
        "domain": "playback", "type": "buildStreamUrl",
        "context": { "baseUrl": banc.jellyfin, "deviceId": "banc-recette-lecture", "accessToken": banc.token, "useCredentials": false },
        "itemId": movie_id,
        "options": { "directPlay": true, "mediaSourceId": source_id }
    }));
    let url = built
        .as_str()
        .or(built["url"].as_str())
        .expect("une adresse")
        .to_owned();
    assert!(url.starts_with(&banc.jellyfin), "adresse absolue vers Jellyfin");
    let range = [("Range".to_owned(), "bytes=0-65535".to_owned())];
    let served = http::request_with("GET", &url, None, None, &range);
    live::report(&format!(
        "flux direct : {} {} ({} octets)",
        served.status,
        served.content_type,
        served.body.len()
    ));
    assert!(matches!(served.status, 200 | 206), "le flux est servi");
    assert!(served.content_type.starts_with("video/"), "{}", served.content_type);

    // 3. Rapports : départ, position à 20 s, arrêt — Jellyfin garde la reprise.
    let playback =
        json!({ "itemId": movie_id, "mediaSourceId": source_id, "isDirectPlay": true, "audioStreamIndex": 1 });
    for intent in [
        json!({ "domain": "playback", "type": "reportStart", "playback": playback, "initialPositionSeconds": 0 }),
        json!({ "domain": "playback", "type": "reportPosition", "seconds": 20, "isPaused": false }),
        json!({ "domain": "playback", "type": "reportStop" }),
        json!({ "domain": "playback", "type": "flushReports" }),
    ] {
        let reply = live::ask(&intent);
        live::report(&format!("playback/{} : {}", intent["type"], live::code(&reply)));
        assert_eq!(live::code(&reply), "ok");
    }
    std::thread::sleep(std::time::Duration::from_millis(800));
    let data = http::get(
        &format!(
            "{}/UserItems/{movie_id}/UserData?userId={}",
            banc.jellyfin, banc.user_id
        ),
        Some(&banc.token),
    )
    .json();
    let ticks = data["PlaybackPositionTicks"].as_i64().unwrap_or(0);
    live::report(&format!("reprise chez Jellyfin : {} s", ticks / 10_000_000));
    assert!(
        (150_000_000..=250_000_000).contains(&ticks),
        "reprise vers 20 s : {data}"
    );
}
