//! La relance à froid et la présence de l'application, éprouvées seules puis
//! contre le TypeScript (cas communs).

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;
use crate::playback::trickplay::testing::assert_json;

const NOW: f64 = 10_000_000.0;

fn me() -> PlaybackOwner {
    PlaybackOwner {
        user_id: "u1".to_owned(),
        device_id: "tv1".to_owned(),
    }
}

fn marker() -> PlaybackMarker {
    PlaybackMarker {
        item_id: "film".to_owned(),
        owner: me(),
        phase: PlaybackMarkerPhase::Playing,
        at: NOW - 60_000.0,
        player_id: "p1".to_owned(),
        series_id: None,
        position_seconds: None,
    }
}

fn detail(item_id: &str, series_id: Option<&str>) -> ColdStartDetail {
    ColdStartDetail {
        item_id: item_id.to_owned(),
        series_id: series_id.map(str::to_owned),
    }
}

#[test]
fn the_detail_page_is_reopened_never_the_player() {
    let landing = cold_start_landing(Some(&marker()), NOW, Some(&me()));
    assert_eq!(landing, ColdStartLanding::Detail(detail("film", None)));
    let episode = PlaybackMarker {
        item_id: "s1e5".to_owned(),
        series_id: Some("serie".to_owned()),
        ..marker()
    };
    let landing = cold_start_landing(Some(&episode), NOW, Some(&me()));
    assert_eq!(landing, ColdStartLanding::Detail(detail("s1e5", Some("serie"))));
    assert_eq!(
        serde_json::to_string(&landing).ok().as_deref(),
        Some(r#"{"kind":"detail","itemId":"s1e5","seriesId":"serie"}"#)
    );
}

#[test]
fn home_without_a_marker_past_three_hours_from_the_future_or_for_someone_else() {
    let home = ColdStartLanding::Home;
    assert_eq!(cold_start_landing(None, NOW, Some(&me())), home);
    assert_eq!(cold_start_landing(Some(&marker()), NOW, None), home);
    let aged = |at: f64| PlaybackMarker { at, ..marker() };
    assert_eq!(
        cold_start_landing(Some(&aged(NOW - COLD_START_FRESH_MS - 1.0)), NOW, Some(&me())),
        home
    );
    assert_ne!(
        cold_start_landing(Some(&aged(NOW - COLD_START_FRESH_MS)), NOW, Some(&me())),
        home
    );
    assert_eq!(
        cold_start_landing(Some(&aged(NOW + 5.0 * 60_000.0)), NOW, Some(&me())),
        home
    );
    let other = PlaybackOwner {
        user_id: "u2".to_owned(),
        device_id: "tv1".to_owned(),
    };
    assert_eq!(cold_start_landing(Some(&marker()), NOW, Some(&other)), home);
    assert_eq!(serde_json::to_string(&home).ok().as_deref(), Some(r#"{"kind":"home"}"#));
}

#[test]
fn an_episode_opens_the_page_of_its_series_the_reread_item_first() {
    let item = |kind: &str, series_id: Option<&str>| TrackingItem {
        kind: Some(kind.to_owned()),
        series_id: series_id.map(str::to_owned),
        ..TrackingItem::default()
    };
    let film = detail("film", None);
    let episode = detail("s1e5", Some("serie"));
    assert_eq!(cold_start_detail_id(&film, Some(&item("Movie", None))), "film");
    assert_eq!(cold_start_detail_id(&film, None), "film");
    assert_eq!(
        cold_start_detail_id(&detail("s1e5", None), Some(&item("Episode", Some("serie")))),
        "serie"
    );
    // Sans l'item (serveur muet), la série que le marqueur a notée.
    assert_eq!(cold_start_detail_id(&episode, None), "serie");
    // Un épisode sans série connue ouvre sa propre fiche.
    assert_eq!(
        cold_start_detail_id(&detail("s1e5", None), Some(&item("Episode", None))),
        "s1e5"
    );
}

#[test]
fn the_marker_is_reread_as_written_and_a_player_only_clears_its_own() {
    let written = playback_marker_json(&PlaybackMarker {
        position_seconds: Some(106.4),
        ..marker()
    });
    assert_eq!(
        written,
        r#"{"itemId":"film","owner":{"userId":"u1","deviceId":"tv1"},"phase":"playing","at":9940000,"playerId":"p1","positionSeconds":106.4}"#
    );
    let read = read_playback_marker(Some(&written));
    assert_eq!(read.as_ref().and_then(|marker| marker.position_seconds), Some(106.4));
    assert!(!should_clear_playback_marker(Some(&written), Some("precedent")));
    assert!(should_clear_playback_marker(Some(&written), Some("p1")));
    assert!(should_clear_playback_marker(Some(&written), None));
    assert!(!should_clear_playback_marker(None, Some("p1")));
}

#[test]
fn an_unreadable_position_or_series_makes_the_marker_unreadable() {
    let valid = playback_marker_json(&marker());
    let with = |extra: &str| valid.replacen('{', &format!("{{{extra},"), 1);
    assert!(read_playback_marker(Some(&valid)).is_some());
    assert!(read_playback_marker(Some(&with(r#""autre":true"#))).is_some());
    assert_eq!(read_playback_marker(Some(&with(r#""positionSeconds":"106""#))), None);
    assert_eq!(read_playback_marker(Some(&with(r#""positionSeconds":null"#))), None);
    assert_eq!(read_playback_marker(Some(&with(r#""seriesId":42"#))), None);
    assert_eq!(read_playback_marker(Some("{pas du json")), None);
    assert_eq!(
        read_playback_marker(Some(r#"{"itemId":"film","phase":"background"}"#)),
        None
    );
    assert_eq!(read_playback_marker(None), None);
}

#[test]
fn the_player_pauses_at_the_control_centre_and_stops_when_the_app_is_left() {
    use AppPresence::{Active, Background, Inactive};
    let glance = presence_step(Active, Inactive);
    assert_eq!((glance.pause, glance.report), (true, PresenceReport::Position));
    for from in [Active, Inactive] {
        let left = presence_step(from, Background);
        assert_eq!((left.pause, left.report), (true, PresenceReport::Stop));
    }
    let back = presence_step(Background, Active);
    assert_eq!(
        serde_json::to_string(&back).ok().as_deref(),
        Some(r#"{"pause":false,"report":"reopen","focusPlay":true,"checkStream":true}"#)
    );
    assert_eq!(presence_step(Inactive, Active).report, PresenceReport::None);
    assert_eq!(presence_step(Background, Inactive).report, PresenceReport::None);
    assert_eq!(presence_of("unknown"), None);
    assert_eq!(presence_of("background"), Some(Background));
}

#[derive(Deserialize)]
struct LandingInput {
    marker: Option<PlaybackMarker>,
    now: f64,
    owner: Option<PlaybackOwner>,
    items: Vec<Option<TrackingItem>>,
}

#[test]
fn the_landing_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<LandingInput, Value>("playback/tracking.coldStart.landing.cases.json");
    assert!(cases.len() >= 50, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let landing = cold_start_landing(input.marker.as_ref(), input.now, input.owner.as_ref());
        let detail_ids = match &landing {
            ColdStartLanding::Home => None,
            ColdStartLanding::Detail(detail) => Some(
                input
                    .items
                    .iter()
                    .map(|item| cold_start_detail_id(detail, item.as_ref()))
                    .collect::<Vec<_>>(),
            ),
        };
        assert_json(
            &json!({ "landing": landing, "detailIds": detail_ids }),
            &case.expected,
            &case.name,
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredInput {
    raw: Option<String>,
    player_ids: Vec<Option<String>>,
}

#[test]
fn the_stored_marker_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<StoredInput, Value>("playback/tracking.coldStart.marker.cases.json");
    assert!(cases.len() >= 35, "le jeu de cas communs est trop mince");
    for case in cases {
        let raw = case.input.raw.as_deref();
        let marker = read_playback_marker(raw);
        let cleared: Vec<bool> = case
            .input
            .player_ids
            .iter()
            .map(|player_id| should_clear_playback_marker(raw, player_id.as_deref()))
            .collect();
        let actual = json!({
            "written": marker.as_ref().map(playback_marker_json),
            "marker": marker,
            "cleared": cleared,
        });
        assert_json(&actual, &case.expected, &case.name);
    }
}

#[test]
fn the_constants_are_those_of_the_typescript() {
    let cases = parity::load::<Value, Value>("playback/tracking.coldStart.constants.cases.json");
    let actual = json!({ "key": PLAYBACK_MARKER_KEY, "freshMs": COLD_START_FRESH_MS });
    assert_eq!(cases.len(), 1);
    assert_json(&actual, &cases[0].expected, &cases[0].name);
}

#[derive(Deserialize)]
struct ResumeInput {
    server: TrackingNextEpisodeResult,
    stop: ColdStartSeriesStop,
}

#[test]
fn the_series_resume_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<ResumeInput, Value>("playback/tracking.coldStartResume.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let resumed = series_resume_after_stop(&case.input.server, &case.input.stop);
        assert_json(&resumed, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct StepInput {
    from: AppPresence,
    to: AppPresence,
}

#[test]
fn the_presence_matches_the_typescript_rules_on_the_shared_cases() {
    let steps = parity::load::<StepInput, Value>("playback/tracking.appPresence.step.cases.json");
    assert_eq!(steps.len(), 9, "chaque passage d'une présence à l'autre");
    for case in steps {
        assert_json(
            &presence_step(case.input.from, case.input.to),
            &case.expected,
            &case.name,
        );
    }
    let states = parity::load::<String, Value>("playback/tracking.appPresence.state.cases.json");
    assert!(states.len() >= 10, "le jeu de cas communs est trop mince");
    for case in states {
        assert_json(&presence_of(&case.input), &case.expected, &case.name);
    }
}
