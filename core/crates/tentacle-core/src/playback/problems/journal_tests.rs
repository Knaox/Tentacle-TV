//! Le journal des échecs, par la porte : ce qu'il retient, ce qu'il ne retient jamais, et celui de l'app d'avant.

use serde_json::{Value, json};

use super::PROBLEM_JOURNAL_KEY;
use crate::host::testing::TestHost;

fn noted(code: &str, line: &str) -> Value {
    json!({
        "domain": "playback", "type": "problemNoted",
        "note": {
            "code": code, "severity": "error", "details": [], "lines": [line], "screen": "/watch/12?token=abc",
            "appliance": { "platform": "ios", "osVersion": "26.3", "formFactor": "phone", "appVersion": "1.55.0" },
        },
    })
}

fn journal(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "playback", "type": "problemJournal" }))["data"].clone()
}

#[test]
fn a_shown_problem_is_kept_with_its_page_and_its_device_and_no_secret() {
    let host = TestHost::with_direct_session();
    let line = "GET https://chez.moi:8096/Items/1?api_key=abc a répondu 500, password: hunter2";
    host.ask(noted("page/serverError", line));
    let kept = journal(&host);
    let entry = &kept[0];
    assert_eq!(entry["screen"], "/watch/12");
    assert_eq!(entry["environment"]["osVersion"], "26.3");
    assert_eq!(
        entry["details"][0],
        "GET https://…/Items/1 a répondu 500, password: •••"
    );
    // Rien ne jouait : la lecture n'y est pour rien.
    assert!(entry.get("playback").is_none());
    let stored = host.platform.item(PROBLEM_JOURNAL_KEY).expect("le journal est gardé");
    assert!(!stored.contains("chez.moi") && !stored.contains("hunter2"), "{stored}");
}

#[test]
fn the_same_problem_at_once_counts_and_fifty_are_kept() {
    let host = TestHost::with_direct_session();
    host.ask(noted("page/timeout", "a"));
    host.ask(noted("page/timeout", "a"));
    assert_eq!(journal(&host)[0]["repeated"], 2);
    host.advance(6_000);
    host.ask(noted("page/timeout", "a"));
    assert_eq!(journal(&host).as_array().unwrap().len(), 2);
    for step in 0..60 {
        host.ask(noted(&format!("page/{step}"), "a"));
    }
    let kept = journal(&host);
    assert_eq!(kept.as_array().unwrap().len(), 50);
    assert_eq!(kept[0]["code"], "page/59");
}

#[test]
fn the_journal_of_the_former_app_is_read_again_and_a_broken_one_costs_nothing() {
    let host = TestHost::with_direct_session();
    let former = json!([
        { "code": "playbackStart/transcodeFailed", "severity": "error", "at": "2026-12-20T10:00:00.000Z",
          "environment": { "platform": "ios", "appVersion": "1.50.0" }, "details": ["HTTP 500"] },
        { "illisible": true },
    ]);
    host.platform.set_item(PROBLEM_JOURNAL_KEY, &former.to_string());
    host.ask(noted("page/timeout", "a"));
    let kept = journal(&host);
    let codes: Vec<&str> = kept
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["code"].as_str())
        .collect();
    assert_eq!(codes, ["page/timeout", "playbackStart/transcodeFailed"]);

    let host = TestHost::with_direct_session();
    host.platform.set_item(PROBLEM_JOURNAL_KEY, "{");
    assert_eq!(journal(&host), json!([]));
}
