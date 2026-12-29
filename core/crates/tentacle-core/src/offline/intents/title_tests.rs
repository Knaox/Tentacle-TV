//! Garder un titre : le lot construit d'après Jellyfin (règle pure), puis par la porte — un
//! film mis en file, une saison qui devient ses épisodes (sans les « manquants »), un refus
//! pour ce qui ne se garde pas.

use serde_json::{Value, json};

use super::title_build::{
    KeepOptions, audio_tracks, batch_size_bytes, container_ext, enqueue_item_of, subtitle_side_cars,
};
use crate::host::HttpMethod;
use crate::host::testing::TEST_USER_ID;
use crate::offline::door_engine_tests::kit::Bench;
use crate::text::measure::size_text;

const MOVIE: &str = "0123456789abcdef0123456789abcdef";
const SEASON: &str = "11112222333344445555666677778888";
const SERIES: &str = "aaaabbbbccccddddeeeeffff00001111";

fn movie() -> Value {
    json!({
        "Id": MOVIE, "Type": "Movie", "Name": "Sintel", "RunTimeTicks": 8_880_000_000_i64,
        "MediaSources": [{ "Id": "src1", "Container": "matroska,webm", "Size": 1_000_000,
            "MediaStreams": [
                { "Type": "Subtitle", "Index": 3, "Codec": "subrip", "Language": "fre", "IsExternal": true, "IsForced": true },
                { "Type": "Subtitle", "Index": 4, "Codec": "ass", "Language": "eng" },
                { "Type": "Subtitle", "Index": 5, "Codec": "PGSSUB", "Language": "eng" },
            ] }],
    })
}

fn options(variant: &str) -> KeepOptions {
    KeepOptions {
        variant: variant.to_owned(),
        preset: "p720".to_owned(),
        auto_delete_after_watch: false,
        auto_delete_delay_minutes: 0,
        audio_stream_index: Some(1),
    }
}

#[test]
fn a_movie_becomes_one_entry_like_the_web_builds_it() {
    assert_eq!(
        container_ext(&movie()),
        "mkv",
        "« matroska » n'est pas une extension sage"
    );
    assert_eq!(
        container_ext(&json!({ "MediaSources": [{ "Container": "mp4,m4v" }] })),
        "mp4"
    );
    // Original : les sous-titres EXTERNES seulement ; Allégé : toutes les pistes texte.
    assert_eq!(subtitle_side_cars(&movie(), "original").len(), 1);
    let light = subtitle_side_cars(&movie(), "light");
    assert_eq!(light.len(), 2);
    assert_eq!(light[0].lang_tag, "fre-forced");
    assert_eq!(light[1].format, "ass");

    let original = enqueue_item_of(&movie(), &options("original")).expect("une entrée");
    assert_eq!(original.media_source_id, "src1");
    assert_eq!(original.expected_size, Some(1_000_000));
    assert_eq!(original.kind, "movie");
    assert_eq!(original.preset, None);
    let lighter = enqueue_item_of(&movie(), &options("light")).expect("une entrée");
    assert_eq!(lighter.container_ext, "mp4");
    assert_eq!(lighter.preset.as_deref(), Some("p720"));
    assert_eq!(lighter.expected_size, None);
    assert_eq!(
        lighter.audio_stream_index,
        Some(1),
        "l'Allégé embarque la piste choisie"
    );
    assert_eq!(original.audio_stream_index, None, "l'Original garde toutes ses pistes");
    assert!(lighter.estimated_size.is_some_and(|size| size > 0));
    assert_eq!(
        batch_size_bytes(&[movie(), movie()], &options("original")),
        Some(2_000_000)
    );
    assert_eq!(batch_size_bytes(&[json!({})], &options("original")), None);
    let dubbed = json!({ "MediaSources": [{ "MediaStreams": [
        { "Type": "Audio", "Index": 1, "DisplayTitle": "Français - AC3 5.1" },
        { "Type": "Audio", "Index": 2, "Language": "eng" },
        { "Type": "Video", "Index": 0 },
    ] }] });
    assert_eq!(
        audio_tracks(&dubbed),
        vec![(1, "Français - AC3 5.1".to_owned()), (2, "eng".to_owned())]
    );
    assert_eq!(size_text(1_503_238_554, "fr"), "1,4 Go");
    assert_eq!(size_text(1_503_238_554, "en-US"), "1.4 GB");
    assert_eq!(size_text(860_000_000, "fr"), "820 Mo");
}

#[test]
fn keeping_a_movie_queues_it_and_a_season_queues_its_real_episodes() {
    let bench = Bench::direct();
    bench.open(json!({}));
    bench.host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/{MOVIE}"),
        200,
        &movie().to_string(),
    );
    let plan = bench.ask("keepTitlePlan", json!({ "itemId": MOVIE, "variant": "original" }));
    assert_eq!(plan["count"], 1, "{plan}");
    assert_eq!(plan["bytes"], 1_000_000);
    assert_eq!(plan["sizeText"], "1 Mo");
    // Les pistes d'un film seul ; droits inconnus ici (Jellyfin du banc muet) : l'Original reste offert.
    assert!(plan["audio"].as_array().is_some_and(Vec::is_empty), "{plan}");
    assert_eq!(plan["original"], true, "{plan}");
    let kept = bench.ask(
        "keepTitle",
        json!({ "itemId": MOVIE, "variant": "original", "freeBytes": 1_i64 << 40 }),
    );
    assert_eq!(kept["outcome"]["accepted"], true, "{kept}");
    assert_eq!(kept["outcome"]["fileIds"].as_array().map(Vec::len), Some(1));

    bench.host.http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/{SEASON}"),
        200,
        &json!({ "Id": SEASON, "Type": "Season", "SeriesId": SERIES }).to_string(),
    );
    let episode = |id: &str, virtual_: bool| {
        json!({ "Id": id, "Type": "Episode", "SeriesId": SERIES, "SeasonId": SEASON, "IndexNumber": 1,
            "LocationType": if virtual_ { "Virtual" } else { "FileSystem" },
            "MediaSources": [{ "Id": id, "Container": "mkv", "Size": 10 }] })
    };
    let body = json!({ "Items": [
        episode("e0000000000000000000000000000001", false),
        episode("e0000000000000000000000000000002", true),
    ] });
    bench.host.http.json(
        HttpMethod::Get,
        &format!("/Shows/{SERIES}/Episodes"),
        200,
        &body.to_string(),
    );
    let plan = bench.ask("keepTitlePlan", json!({ "itemId": SEASON, "variant": "original" }));
    assert_eq!(plan["count"], 1, "l'épisode « manquant » n'a rien à garder : {plan}");
    let url = bench
        .host
        .http
        .urls()
        .into_iter()
        .find(|url| url.contains("/Episodes"))
        .unwrap_or_default();
    assert!(url.contains(&format!("SeasonId={SEASON}")), "{url}");

    let refused = bench.reply(
        "keepTitle",
        json!({ "itemId": "../x", "variant": "original", "freeBytes": 1 }),
    );
    assert_eq!(refused["status"], "refused", "{refused}");
    let refused = bench.reply(
        "keepTitle",
        json!({ "itemId": MOVIE, "variant": "best", "freeBytes": 1 }),
    );
    assert_eq!(refused["status"], "refused", "{refused}");
}

#[test]
fn the_window_offers_what_the_server_allows_this_account() {
    // Défaut A-4 : la photo des droits est vide tant que personne ne les a lus ; la fenêtre les relit.
    let bench = Bench::server();
    bench.open(json!({}));
    bench.host.http.json(
        HttpMethod::Get,
        "/api/downloads/capabilities",
        200,
        r#"{"downloads":true,"remuxDownloads":false,"lightDownloads":true,"audioConversion":true,"lightPresets":["p1080","p720","p480"]}"#,
    );
    bench.host.http.json(
        HttpMethod::Get,
        &format!("/api/jellyfin/Users/{TEST_USER_ID}/Items/{MOVIE}"),
        200,
        &movie().to_string(),
    );
    let plan = bench.ask("keepTitlePlan", json!({ "itemId": MOVIE, "variant": "light" }));
    assert_eq!(plan["original"], true, "{plan}");
    let labels: Vec<&str> = plan["lightPresets"]
        .as_array()
        .map(|list| list.iter().filter_map(|p| p["label"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(labels, ["1080p", "720p", "480p"], "{plan}");
}

#[test]
fn a_season_kept_again_skips_the_episodes_already_on_the_device() {
    let bench = Bench::direct();
    bench.open(json!({}));
    let episode = |id: &str| {
        json!({ "Id": id, "Type": "Episode", "SeriesId": SERIES, "SeasonId": SEASON, "IndexNumber": 1,
            "LocationType": "FileSystem", "MediaSources": [{ "Id": id, "Container": "mkv", "Size": 10 }] })
    };
    let (first, second) = ("e0000000000000000000000000000001", "e0000000000000000000000000000002");
    let user_item = |id: &str| format!("/Users/{TEST_USER_ID}/Items/{id}");
    bench
        .host
        .http
        .json(HttpMethod::Get, &user_item(first), 200, &episode(first).to_string());
    let season = json!({ "Id": SEASON, "Type": "Season", "SeriesId": SERIES });
    bench
        .host
        .http
        .json(HttpMethod::Get, &user_item(SEASON), 200, &season.to_string());
    let body = json!({ "Items": [episode(first), episode(second)] });
    bench.host.http.json(
        HttpMethod::Get,
        &format!("/Shows/{SERIES}/Episodes"),
        200,
        &body.to_string(),
    );
    let keep = |item: &str, variant: &str| {
        bench.ask(
            "keepTitle",
            json!({ "itemId": item, "variant": variant, "freeBytes": 1_i64 << 40 }),
        )
    };
    // Le premier épisode, gardé seul (en route) ; puis la saison, dans l'autre variante.
    assert_eq!(
        keep(first, "original")["outcome"]["fileIds"].as_array().map(Vec::len),
        Some(1)
    );
    let season = keep(SEASON, "light");
    assert_eq!(season["outcome"]["accepted"], true, "{season}");
    assert_eq!(
        season["outcome"]["fileIds"].as_array().map(Vec::len),
        Some(1),
        "seul le second épisode part : {season}"
    );
    // Toute la saison est prise : rien à garder.
    let again = bench.reply(
        "keepTitle",
        json!({ "itemId": SEASON, "variant": "original", "freeBytes": 1 }),
    );
    assert_eq!(again["status"], "refused", "{again}");
}
