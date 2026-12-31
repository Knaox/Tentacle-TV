//! Les formats partagés, demandés PAR LA PORTE : du JSON entre, du JSON sort.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("text"), &kind));
    reply["data"].clone()
}

/// Le 29 septembre 2026 à 11:48 UTC.
const INSTANT: f64 = 1_790_682_480_000.0;

#[test]
fn a_whole_screen_of_clocks_comes_in_one_answer() {
    assert_eq!(
        data(json!({ "domain": "text", "type": "mediaClocks", "seconds": [3909, 247.9, -3] })),
        json!(["1:05:09", "4:07", "0:00"])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "mediaClocksMs", "ms": [247_000, null] })),
        json!(["4:07", super::super::clock::UNKNOWN_CLOCK])
    );
}

#[test]
fn dates_are_written_in_the_language_and_the_offset_of_the_device() {
    let items = json!([
        { "atMs": INSTANT, "offsetMinutes": 120, "style": "moment" },
        { "atMs": INSTANT, "style": "dayLong" },
    ]);
    assert_eq!(
        data(json!({ "domain": "text", "type": "whenTexts", "lang": "fr", "items": items })),
        json!(["29 sept., 13:48", "29 septembre 2026"])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "whenTexts", "lang": "en", "items": items })),
        json!(["Sep 29, 01:48 PM", "September 29, 2026"])
    );
    let days = json!([{ "day": "2026-09-29", "style": "day" }, { "day": "2026-02-30", "style": "day" }]);
    assert_eq!(
        data(json!({ "domain": "text", "type": "dayTexts", "lang": "fr", "items": days })),
        json!(["29 sept. 2026", null])
    );
}

#[test]
fn durations_and_sizes_are_written_by_the_whole_screen() {
    let items = json!([{ "ms": 3_900_000, "style": "length" }, { "ms": 20_000, "style": "wait" }, { "ms": -1, "style": "delay" }]);
    assert_eq!(
        data(json!({ "domain": "text", "type": "durationTexts", "lang": "fr", "items": items })),
        json!(["1 h 05", "moins d'une minute", null])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "sizeTexts", "lang": "en", "bytes": [5_153_960_755_i64, null] })),
        json!(["4.8 GB", "Unknown size"])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "rateTexts", "lang": "fr", "bytesPerSecond": [3_145_728, null] })),
        json!(["3 Mo/s", null])
    );
}

#[test]
fn the_months_have_their_names_in_both_languages() {
    let names = data(json!({ "domain": "text", "type": "monthNames", "lang": "fr-FR" }));
    assert_eq!(
        (&names["short"][8], &names["long"][8]),
        (&json!("sept."), &json!("septembre"))
    );
    let names = data(json!({ "domain": "text", "type": "monthNames", "lang": "en" }));
    assert_eq!(
        (&names["short"][11], &names["long"][0]),
        (&json!("Dec"), &json!("January"))
    );
}

#[test]
fn the_calendar_goes_both_ways_and_never_overflows() {
    assert_eq!(
        data(json!({ "domain": "text", "type": "civilTimes", "items": [{ "atMs": INSTANT, "offsetMinutes": 120 }] })),
        json!([{ "year": 2026, "month": 9, "day": 29, "hour": 13, "minute": 48 }])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "civilDays", "days": [20_773, i64::MAX] })),
        json!([{ "year": 2026, "month": 11, "day": 16 }, null])
    );
    let dates = json!([{ "year": 2026, "month": 11, "day": 16 }, { "year": i64::MAX, "month": 1, "day": 1 }]);
    assert_eq!(
        data(json!({ "domain": "text", "type": "dayNumbers", "dates": dates })),
        json!([20_773, null])
    );
    // Un instant hors de toute date ne fait pas tomber le moteur.
    let far = data(json!({ "domain": "text", "type": "whenTexts", "lang": "fr",
        "items": [{ "atMs": 1e300, "style": "monthYear" }] }));
    assert!(far[0].is_string());
}

#[test]
fn dates_are_read_and_numbers_written_as_javascript_does() {
    assert_eq!(
        data(json!({ "domain": "text", "type": "parsedDates", "values": ["2026-09-29T11:48:00Z", "hier"] })),
        json!([INSTANT as i64, null])
    );
    assert_eq!(
        data(json!({ "domain": "text", "type": "numberTexts", "values": [8.0, 2.5] })),
        json!(["8", "2.5"])
    );
}
