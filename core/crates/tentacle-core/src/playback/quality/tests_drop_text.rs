//! Les mots d'une baisse, son message et les primitives de JavaScript,
//! éprouvés seuls puis contre le TypeScript (cas communs).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::js_number_parse::js_number_from_text;
use super::js_uri::js_decode_uri_component;
use super::tests_drop::{Outcome, outcome};
use super::*;
use crate::parity;
use crate::playback::js_number::js_number_string;

#[test]
fn megabits_read_in_the_language_of_the_interface() {
    assert_eq!(format_mbps(6_400_000.0, Some("en")), "6.4");
    assert_eq!(format_mbps(6_400_000.0, Some("fr")), "6,4");
    assert_eq!(format_mbps(14_200_000.0, Some("fr")), "14");
    // Une balise mal formée : `Intl` la refuse, `toFixed` écrit.
    assert_eq!(format_mbps(1_450_000.0, Some("fr_FR")), "1.4");
    assert_eq!(format_mbps(1_450_000.0, Some("fr-FR")), "1,5");
    let text = quality_drop_text(&QualityDrop::RemoteLimit { limit_bps: 4e6 }, Some("en"));
    assert_eq!(text.key, "player:qualityDrop.remoteLimit");
    assert_eq!(text.menu_key, "player:qualityDropMenu.remoteLimit");
    assert_eq!(text.values.get("limit"), Some("4.0"));
}

#[test]
fn the_notice_comes_with_its_words_when_it_is_due() {
    let input = |started| QualityDropNoticeInput {
        drop: Some(QualityDrop::Network {
            measured_bps: 6_400_000.0,
            needed_bps: 14e6,
        }),
        started,
        dismissed: Some(false),
        shown: Vec::new(),
    };
    let view = quality_drop_notice_view(&input(true), Some("fr"));
    let view = view.as_ref();
    assert_eq!(view.map(|view| view.key.as_str()), Some("network"));
    assert_eq!(
        view.map(|view| view.text.key.as_str()),
        Some("player:qualityDrop.network")
    );
    assert_eq!(view.and_then(|view| view.text.values.get("measured")), Some("6,4"));
    assert_eq!(view.map(|view| view.duration_ms), Some(QUALITY_DROP_NOTICE_MS));
    // Pas encore d'image : rien à dire.
    assert_eq!(quality_drop_notice_view(&input(false), Some("fr")), None);
}

#[test]
fn the_notice_waits_for_the_first_picture_and_is_said_once() {
    let network = QualityDrop::Network {
        measured_bps: 6e6,
        needed_bps: 14e6,
    };
    let due = |started, dismissed, shown: &[&str]| {
        quality_drop_notice_due(&QualityDropNoticeInput {
            drop: Some(network),
            started,
            dismissed,
            shown: shown.iter().map(|key| (*key).to_owned()).collect(),
        })
    };
    assert_eq!(due(true, Some(false), &[]).as_deref(), Some("network"));
    assert_eq!(due(false, Some(false), &[]), None);
    // Les rappels du compte pas encore lus : on attend.
    assert_eq!(due(true, None, &[]), None);
    assert_eq!(due(true, Some(true), &[]), None);
    assert_eq!(due(true, Some(false), &["network"]), None);
    assert_eq!((QUALITY_DROP_HINT, QUALITY_DROP_NOTICE_MS), ("autoQuality", 6000.0));
}

/// Ce que rend une règle qui peut lever : sa valeur, ou le code du refus.
#[derive(Deserialize)]
struct MbpsInput {
    bps: f64,
    locale: String,
}

#[test]
fn the_written_megabits_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MbpsInput, String>("playback/quality.formatMbps.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(
            format_mbps(case.input.bps, Some(&case.input.locale)),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[derive(Deserialize)]
struct TextInput {
    drop: QualityDrop,
    locale: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextShape {
    key: String,
    menu_key: String,
    values: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextExpected {
    key: String,
    text: TextShape,
    value_order: Vec<String>,
}

#[test]
fn the_words_of_a_drop_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<TextInput, TextExpected>("playback/quality.dropText.cases.json");
    assert!(cases.len() >= 48, "le jeu de cas communs est trop mince");
    for case in cases {
        let (drop, name) = (&case.input.drop, &case.name);
        let text = quality_drop_text(drop, Some(&case.input.locale));
        assert_eq!(quality_drop_key(drop), case.expected.key, "clé — {name}");
        assert_eq!(text.key, case.expected.text.key, "phrase — {name}");
        assert_eq!(text.menu_key, case.expected.text.menu_key, "menu — {name}");
        assert_eq!(text.values.keys(), case.expected.value_order, "ordre — {name}");
        let values: BTreeMap<String, String> = text
            .values
            .iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        assert_eq!(values, case.expected.text.values, "valeurs — {name}");
    }
}

#[test]
fn the_javascript_primitives_match_on_the_shared_cases() {
    let numbers = parity::load::<String, String>("playback/quality.jsNumber.cases.json");
    assert!(numbers.len() >= 50, "le jeu de cas communs est trop mince");
    for case in numbers {
        let value = js_number_from_text(Some(&case.input));
        let written = if value == 0.0 && value.is_sign_negative() {
            "-0".to_owned()
        } else {
            js_number_string(value)
        };
        assert_eq!(written, case.expected, "Number — {}", case.name);
    }
    let escapes = parity::load::<String, Outcome<String>>("playback/quality.jsDecodeUri.cases.json");
    assert!(escapes.len() >= 30, "le jeu de cas communs est trop mince");
    for case in escapes {
        assert_eq!(
            outcome(js_decode_uri_component(&case.input)),
            case.expected,
            "decodeURIComponent — {}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoticeConstants {
    hint: String,
    notice_ms: f64,
}

#[test]
fn the_notice_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<QualityDropNoticeInput, Option<String>>("playback/quality.dropNotice.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(quality_drop_notice_due(&case.input), case.expected, "{}", case.name);
    }
    let constants = parity::load::<Option<()>, NoticeConstants>("playback/quality.dropNoticeConstants.cases.json");
    assert_eq!(constants[0].expected.hint, QUALITY_DROP_HINT);
    assert_eq!(constants[0].expected.notice_ms, QUALITY_DROP_NOTICE_MS);
}
