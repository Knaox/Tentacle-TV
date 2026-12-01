//! La synchronisation, éprouvée seule puis contre le TypeScript (cas communs).

use serde::Deserialize;

use super::*;
use crate::offline::rules::js_json::{JsValue, js_json_parse};
use crate::parity;

#[test]
fn an_old_server_that_announces_nothing_new_keeps_what_it_had() {
    // Remux et conversion audio absents : ils suivent l'Allégé, avec les trois paliers historiques.
    let old = js_json_parse(r#"{"downloads":true,"lightDownloads":true}"#);
    let parsed = parse_capabilities(old.as_ref());
    assert!(parsed.downloads && parsed.remux_downloads && parsed.audio_conversion);
    assert_eq!(parsed.light_presets, DEFAULT_LIGHT_PRESETS);
    // Un serveur récent dit lui-même ce qu'il sert : `pmax` seul est un cas normal.
    let recent =
        js_json_parse(r#"{"downloads":true,"lightDownloads":false,"remuxDownloads":true,"lightPresets":["pmax"]}"#);
    let parsed = parse_capabilities(recent.as_ref());
    assert!(parsed.remux_downloads && !parsed.light_downloads && !parsed.audio_conversion);
    assert_eq!(parsed.light_presets, ["pmax"]);
    assert_eq!(parse_capabilities(None), no_capabilities());
}

#[derive(Deserialize)]
struct CapabilitiesInput {
    #[serde(default)]
    raw: Option<JsValue>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapabilitiesExpected {
    capabilities: OfflineDownloadCapabilities,
    none: OfflineDownloadCapabilities,
    default_presets: Vec<String>,
}

#[test]
fn the_capabilities_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<CapabilitiesInput, CapabilitiesExpected>("offline/sync.capabilities.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        let parsed = parse_capabilities(case.input.raw.as_ref());
        assert_eq!(parsed, case.expected.capabilities, "{}", case.name);
        assert_eq!(no_capabilities(), case.expected.none, "aucun droit");
        assert_eq!(case.expected.default_presets, DEFAULT_LIGHT_PRESETS, "paliers");
    }
}

fn report(played: bool, position_ticks: f64, occurred_at_utc: f64) -> OfflineReportFacts {
    OfflineReportFacts {
        item_id: "abc".to_owned(),
        position_ticks,
        played,
        unplayed: false,
        occurred_at_utc,
    }
}

#[test]
fn a_watched_title_is_marked_played_and_a_partial_stop_never_unmarks() {
    let watched = report_request(&report(true, 5.0, 784_111_777_000.0), "u 1");
    assert_eq!(
        watched.path,
        "Users/u%201/PlayedItems/abc?datePlayed=1994-11-06T08%3A49%3A37.000Z"
    );
    assert_eq!(watched.body, None);
    let stopped = report_request(&report(false, 5.0, 0.0), "u");
    assert_eq!(stopped.path, "UserItems/abc/UserData");
    let body = stopped.body.as_ref().and_then(|body| serde_json::to_string(body).ok());
    assert_eq!(body.as_deref(), Some(r#"{"PlaybackPositionTicks":5.0}"#));
    assert_eq!(report_body(&report(true, 5.0, 1_000.0)).playback_position_ticks, 0.0);
}

#[test]
fn the_drain_passes_lost_titles_and_stops_on_everything_else() {
    assert_eq!(drain_outcome(Some(204.0)), OfflineDrainOutcome::Synced);
    assert_eq!(drain_outcome(Some(404.0)), OfflineDrainOutcome::Skipped);
    assert_eq!(drain_outcome(Some(401.0)), OfflineDrainOutcome::Stop);
    assert_eq!(drain_outcome(None), OfflineDrainOutcome::Stop);
    let newer = OfflineServerLastPlayed {
        last_played_at_ms: Some(2_000.0),
    };
    assert!(server_is_newer(&report(false, 0.0, 1_000.0), Some(&newer)));
    assert!(!server_is_newer(&report(false, 0.0, 1_000.0), None));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportInput {
    report: OfflineReportFacts,
    user_id: String,
    #[serde(default)]
    server: Option<OfflineServerLastPlayed>,
    status: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportExpected {
    body: OfflineReportBody,
    request: OfflineReportRequest,
    outcome: OfflineDrainOutcome,
    server_is_newer: bool,
}

#[test]
fn the_reports_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ReportInput, ReportExpected>("offline/sync.reportBody.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        assert_eq!(report_body(&input.report), expected.body, "corps — {name}");
        assert_eq!(
            report_request(&input.report, &input.user_id),
            expected.request,
            "requête — {name}"
        );
        assert_eq!(drain_outcome(input.status), expected.outcome, "drain — {name}");
        let newer = server_is_newer(&input.report, input.server.as_ref());
        assert_eq!(newer, expected.server_is_newer, "plus récent — {name}");
    }
}

/// « Marquer comme non vu » hors ligne (J-5) : le geste d'en ligne, `DELETE PlayedItems` ; repris
/// ensuite pour une partie, la position part AVEC `Played: false` ; « vu » l'emporte toujours.
#[test]
fn an_explicit_unplayed_report_replays_the_online_gesture() {
    let mut facts = report(false, 0.0, 1_700_000_000_000.0);
    facts.unplayed = true;
    let request = report_request(&facts, "u 1");
    assert_eq!(
        (request.method.as_str(), request.path.as_str(), request.body),
        ("DELETE", "Users/u%201/PlayedItems/abc", None)
    );
    facts.position_ticks = 5_000.0;
    let request = report_request(&facts, "u 1");
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("POST", "UserItems/abc/UserData")
    );
    let body = request.body.expect("un corps");
    assert_eq!((body.played, body.playback_position_ticks), (Some(false), 5_000.0));
    assert!(body.last_played_date.is_some());
    // Un rapport « vu » ne porte jamais le drapeau ; s'il le portait, « vu » gagnerait.
    facts.played = true;
    assert_eq!(report_request(&facts, "u").method, "POST");
    assert!(report_request(&facts, "u").path.starts_with("Users/u/PlayedItems/abc"));
}
