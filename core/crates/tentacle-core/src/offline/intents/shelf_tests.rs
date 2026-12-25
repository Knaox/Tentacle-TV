//! L'écran des titres gardés, demandé PAR LA PORTE en une fois.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("offline"), &kind));
    reply["data"].clone()
}

/// Une entrée telle que `offline.list` la rend.
fn entry(file: i64, item: &str, series: Option<(&str, i64, i64)>, status: &str) -> Value {
    json!({
        "id": file, "itemId": item, "mediaSourceId": item, "variant": "original", "preset": null,
        "relPath": "x", "expectedSize": 10, "bytesDone": 1, "status": status, "errorCode": null,
        "audioStreamIndex": null, "burnSubtitleIndex": null, "retryCount": 0, "lastErrorAt": null,
        "nextRetryAt": null, "phase": null, "subtitlesDone": null, "sourcePath": null,
        "subtitlesExpected": 0, "title": format!("Titre {item}"), "seriesName": series.map(|s| s.0),
        "kind": if series.is_some() { "episode" } else { "movie" },
        "seriesId": series.map(|s| format!("{}-id", s.0)), "seasonId": series.map(|s| format!("{}-s{}", s.0, s.1)),
        "libraryId": null, "libraryName": null, "libraryType": null,
        "indexNumber": series.map(|s| s.2), "parentIndexNumber": series.map(|s| s.1), "runtimeTicks": null,
        "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0, "deleteScheduledAt": null,
        "played": false, "positionTicks": 0, "createdAt": 0, "lastPlayedAt": null, "pausedByUser": false,
    })
}

#[test]
fn a_selection_follows_its_gestures_and_says_the_header_box() {
    let ask = |selection: Value, gesture: Value| {
        data(
            json!({ "domain": "offline", "type": "keptSelection", "selection": selection,
            "present": [1, 2, 3], "gesture": gesture }),
        )
    };
    assert_eq!(
        ask(json!([1, 9]), json!({ "kind": "prune" })),
        json!({ "selection": [1.0], "state": "partielle" })
    );
    assert_eq!(
        ask(json!([1]), json!({ "kind": "toggle", "id": 1 })),
        json!({ "selection": [], "state": "aucune" })
    );
    assert_eq!(
        ask(json!([1]), json!({ "kind": "toggleAll" })),
        json!({ "selection": [1.0, 2.0, 3.0], "state": "totale" })
    );
    assert_eq!(ask(json!([1, 2, 3]), Value::Null)["state"], "totale");
}

#[test]
fn a_page_of_kept_titles_comes_ordered_and_named() {
    let entries = json!([
        entry(3, "e6", Some(("Severance", 2, 6)), "complete"),
        entry(2, "e5", Some(("Severance", 2, 5)), "complete"),
        entry(1, "film", None, "complete"),
    ]);
    let page = data(json!({ "domain": "offline", "type": "keptRows", "entries": entries }));
    assert_eq!(page["series"], json!(["Severance"]));
    let ids: Vec<&Value> = page["rows"]
        .as_array()
        .expect("des lignes")
        .iter()
        .map(|row| &row["fileId"])
        .collect();
    assert_eq!(ids, [&json!(1), &json!(2), &json!(3)]);
    assert_eq!(page["rows"][0]["alone"]["key"], Value::Null);
    assert_eq!(page["rows"][1]["inSeries"]["key"], "downloads:episodeLine");
    assert_eq!(page["rows"][1]["alone"]["key"], "downloads:episodeLineSeries");
}

#[test]
fn the_buttons_of_a_row_say_what_the_device_keeps() {
    let items = json!([{ "state": "complete" }, { "state": "error" }, { "state": null, "episode": true }]);
    let buttons = data(json!({ "domain": "offline", "type": "keepButtons", "items": items }));
    assert_eq!(
        (&buttons[0]["onDevice"], &buttons[0]["offered"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        (&buttons[1]["inFlight"], &buttons[1]["offered"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        (&buttons[2]["labelKey"], &buttons[2]["offered"]),
        (&json!("downloads:episodeDownload"), &json!(true))
    );
}

#[test]
fn removing_a_season_takes_its_files_and_counts_its_titles() {
    let entries = json!([
        entry(1, "e5", Some(("Severance", 2, 5)), "complete"),
        entry(2, "e5", Some(("Severance", 2, 5)), "error"),
        entry(3, "e6", Some(("Severance", 2, 6)), "canceled"),
        entry(4, "film", None, "complete"),
    ]);
    let plan = data(json!({ "domain": "offline", "type": "removalPlan", "entries": entries,
        "target": { "kind": "season", "id": "Severance-s2" } }));
    assert_eq!(plan, json!({ "offered": true, "files": [1, 2], "titles": 1 }));
}

#[test]
fn the_batch_on_its_way_advances_from_one_answer_to_the_next() {
    let row = |id: i64, status: &str, done: i64| json!({ "id": id, "status": status, "bytesDone": done, "expectedSize": 100, "pausedByUser": false });
    let ask = |previous: Value, entries: Value, live: Value| {
        data(json!({ "domain": "offline", "type": "queueLot", "previous": previous, "entries": entries, "live": live }))
    };
    let first = ask(
        Value::Null,
        json!([row(1, "downloading", 10), row(2, "queued", 0)]),
        json!([{ "id": 1, "bytesDone": 50, "expectedSize": 100, "rateBps": 10 }]),
    );
    assert_eq!(first["progress"]["ratio"], json!(0.25));
    assert_eq!(first["progress"]["bytesPerSecond"], json!(10.0));
    // Un titre fini reste compté : la barre ne repart pas de zéro.
    let second = ask(
        first["lot"].clone(),
        json!([row(1, "complete", 100), row(2, "downloading", 0)]),
        json!([]),
    );
    assert_eq!(
        (&second["progress"]["done"], &second["progress"]["count"]),
        (&json!(1.0), &json!(2.0))
    );
    assert_eq!(second["progress"]["ratio"], json!(0.5));
}

#[test]
fn the_button_of_a_series_reads_the_episode_to_resume() {
    let mut started = entry(2, "e6", Some(("Severance", 2, 6)), "complete");
    started["positionTicks"] = json!(6_000_000_000_i64);
    started["runtimeTicks"] = json!(30_000_000_000_i64);
    started["lastPlayedAt"] = json!(5);
    let episodes = json!([entry(1, "e5", Some(("Severance", 2, 5)), "complete"), started]);
    let ask = |episodes: Value| data(json!({ "domain": "offline", "type": "seriesPlayTarget", "episodes": episodes }));
    assert_eq!(ask(episodes)["itemId"], "e6");
    assert_eq!(ask(json!([])), Value::Null);
}

#[test]
fn a_kept_file_names_its_tracks_and_its_subtitles() {
    let track = |lang: Value| json!({ "lang": lang, "title": null, "codec": null, "forced": null, "sdh": null });
    let tracks = json!([{ "track": track(json!("fr")), "fallback": "Piste 1" },
        { "track": track(Value::Null), "fallback": "Piste 2" }]);
    let labels = data(json!({ "domain": "offline", "type": "localTrackLabels", "tracks": tracks, "locale": "fr" }));
    assert_eq!(labels, json!(["Français", "Piste 2"]));
    let names = json!(["3-fre-forced.srt", "affiche.jpg"]);
    let sidecars = data(json!({ "domain": "offline", "type": "sideCarNames", "names": names }));
    assert_eq!(
        (&sidecars[0]["jfIndex"], &sidecars[0]["forced"]),
        (&json!(3.0), &json!(true))
    );
    assert_eq!(sidecars[1], Value::Null);
}

#[test]
fn the_last_word_on_keeping_is_read_for_its_account() {
    let ask = |account: Value| {
        data(
            json!({ "domain": "offline", "type": "lastKeepRight", "stored": "{\"abcd\":false}", "accountId": account }),
        )
    };
    assert_eq!(ask(json!("abcd")), json!(false));
    assert_eq!(ask(json!("autre")), Value::Null);
    assert_eq!(ask(Value::Null), Value::Null);
}
