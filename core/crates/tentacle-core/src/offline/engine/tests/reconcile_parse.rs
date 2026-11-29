//! La lecture de l'état de visionnage du serveur (`reconcile.test.ts`,
//! « parseUserDataItems »), éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;

use crate::offline::engine::reconcile::{OfflineServerUserData, parse_user_data_items, parse_user_data_items_in_zone};
use crate::offline::rules::js_json::{JsValue, js_json_parse};
use crate::parity;

/// `Date.parse("2026-09-06T10:00:00.000Z")`.
const SEEN_AT: f64 = 1_788_688_800_000.0;

fn parsed(json: &str) -> Vec<OfflineServerUserData> {
    parse_user_data_items(&js_json_parse(json).expect("un JSON lisible"))
}

fn entry(item_id: &str, played: bool, position_ticks: f64, last_played_at_ms: Option<f64>) -> OfflineServerUserData {
    OfflineServerUserData {
        item_id: item_id.to_owned(),
        played,
        position_ticks,
        last_played_at_ms,
    }
}

#[test]
fn it_reads_items_user_data_and_the_date_and_ignores_what_has_no_identifier() {
    let entries = parsed(
        r#"{"Items":[
            {"Id":"a","UserData":{"Played":true,"PlaybackPositionTicks":0,"LastPlayedDate":"2026-09-06T10:00:00.000Z"}},
            {"Id":"b","UserData":{"Played":false,"PlaybackPositionTicks":1234}},
            {"UserData":{"Played":true}},
            {"Id":"c","UserData":{"PlaybackPositionTicks":-5,"LastPlayedDate":"pas une date"}}
        ]}"#,
    );
    assert_eq!(
        entries,
        [
            entry("a", true, 0.0, Some(SEEN_AT)),
            entry("b", false, 1_234.0, None),
            entry("c", false, 0.0, None),
        ]
    );
}

#[test]
fn it_accepts_a_bare_list_and_never_refuses() {
    assert_eq!(parsed(r#"[{"Id":"x"}]"#), [entry("x", false, 0.0, None)]);
    assert!(parsed("null").is_empty());
    assert!(parsed(r#""n'importe quoi""#).is_empty());
    assert!(parsed(r#"{"Items":{"0":{"Id":"x"}}}"#).is_empty());
}

#[test]
fn the_dates_of_jellyfin_are_read_to_the_millisecond() {
    // Sept décimales (les ticks de .NET) : la milliseconde, le reste tombe.
    let entries = parsed(
        r#"[{"Id":"a","UserData":{"LastPlayedDate":"2026-09-06T10:00:00.1234567Z"}},
            {"Id":"b","UserData":{"LastPlayedDate":"0001-01-01T00:00:00.0000000Z"}},
            {"Id":"c","UserData":{"PlaybackPositionTicks":108000000000.75,"LastPlayedDate":1788688800000}}]"#,
    );
    assert_eq!(
        entries,
        [
            entry("a", false, 0.0, Some(SEEN_AT + 123.0)),
            // La date « jamais » de .NET est une date pour JavaScript.
            entry("b", false, 0.0, Some(-62_135_596_800_000.0)),
            // Une position se tronque vers le bas ; une date qui n'est pas un texte n'en est pas une.
            entry("c", false, 108_000_000_000.0, None),
        ]
    );
}

#[test]
fn a_date_without_a_zone_is_read_in_utc_or_in_the_zone_of_the_device() {
    // Jellyfin n'en envoie pas ; JavaScript la lirait dans le fuseau de l'appareil.
    let raw = js_json_parse(
        r#"[{"Id":"x","UserData":{"LastPlayedDate":"2026-09-06T10:00:00"}},
            {"Id":"y","UserData":{"LastPlayedDate":"2026-09-06T10:00:00.000Z"}}]"#,
    )
    .expect("un JSON lisible");
    let utc = parse_user_data_items(&raw);
    assert_eq!(
        (utc[0].last_played_at_ms, utc[1].last_played_at_ms),
        (Some(SEEN_AT), Some(SEEN_AT))
    );
    // Un appareil à UTC+2 : dix heures chez lui, c'est huit heures en UTC — la date à fuseau ne bouge pas.
    let paris = parse_user_data_items_in_zone(&raw, 7_200_000.0);
    assert_eq!(
        (paris[0].last_played_at_ms, paris[1].last_played_at_ms),
        (Some(SEEN_AT - 7_200_000.0), Some(SEEN_AT))
    );
}

#[test]
fn an_entry_crosses_the_door_under_its_typescript_names() {
    let written = serde_json::to_string(&entry("a", true, 0.0, None)).expect("sérialisable");
    assert_eq!(
        written,
        r#"{"itemId":"a","played":true,"positionTicks":0.0,"lastPlayedAtMs":null}"#
    );
    // Ce que la page envoie à la commande du bureau se relit tel quel.
    let read: OfflineServerUserData =
        serde_json::from_str(r#"{"itemId":"a","played":false,"positionTicks":900,"lastPlayedAtMs":5000}"#)
            .expect("lisible");
    assert_eq!(read, entry("a", false, 900.0, Some(5_000.0)));
}

#[derive(Deserialize)]
struct ParseInput {
    #[serde(default)]
    raw: Option<JsValue>,
}

#[test]
fn the_parsing_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ParseInput, Vec<OfflineServerUserData>>("offline/engine.parseUserDataItems.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let raw = case.input.raw.unwrap_or(JsValue::Null);
        assert_eq!(parse_user_data_items(&raw), case.expected, "{}", case.name);
    }
}
