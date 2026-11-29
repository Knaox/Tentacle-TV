//! La parité du tableau de bord avec le TypeScript (`attentionModel.parity.test.ts`).

use serde_json::Value;

use super::advice::{AdviceLocale, SetupCheck, jellyfin_advice};
use super::{AttentionSources, build_admin_attention};
use crate::parity;

#[test]
fn attention_matches_typescript() {
    for case in parity::load::<AttentionSources, Value>("admin/attention.cases.json") {
        parity::assert_same_json(&build_admin_attention(&case.input), &case.expected, &case.name);
    }
}

#[test]
fn attention_through_the_door() {
    parity::assert_door_parity("admin", "attention", "admin/attention.cases.json", 40);
}

#[derive(serde::Deserialize)]
struct AdviceInput {
    checks: Vec<SetupCheck>,
    locale: AdviceLocale,
}

#[test]
fn advice_matches_typescript() {
    for case in parity::load::<AdviceInput, Value>("admin/jellyfinAdvice.cases.json") {
        parity::assert_same_json(
            &jellyfin_advice(&case.input.checks, &case.input.locale),
            &case.expected,
            &case.name,
        );
    }
    parity::assert_door_parity("admin", "jellyfinAdvice", "admin/jellyfinAdvice.cases.json", 10);
}

#[test]
fn absent_and_null_sources_differ() {
    let pending: AttentionSources = serde_json::from_str(r#"{"dismissed":{}}"#).unwrap();
    assert!(!build_admin_attention(&pending).settled);
    let failed: AttentionSources = serde_json::from_str(
        r#"{"jellyfin":null,"adminKey":null,"databaseDown":null,"tmdbConfigured":null,"links":null,
            "jellyfinSetup":null,"jellyfinVersion":null,"serverUpdate":null,"refusedExtensions":null,"dismissed":{}}"#,
    )
    .unwrap();
    assert!(build_admin_attention(&failed).settled);
}
