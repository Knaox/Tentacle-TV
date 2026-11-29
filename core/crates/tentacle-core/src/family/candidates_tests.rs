//! `familyCandidates` face au TypeScript, sur les cas communs — le tri par
//! nom rendu par l'hôte de doublures.

use serde::Deserialize;
use serde_json::Value;

use super::candidates::{FamilyCandidateOptions, FamilyCandidateSource, family_candidates};
use super::testing::assert_parity;
use crate::host::testing::TestHost;
use crate::parity;

#[derive(Deserialize)]
struct Input {
    users: Vec<FamilyCandidateSource>,
    options: FamilyCandidateOptions,
}

#[test]
fn matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Input, Value>("family/candidates.cases.json");
    assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    let context = host.context();
    for case in cases {
        let found = host
            .block_on(family_candidates(&context, &case.input.users, &case.input.options))
            .expect("triés");
        let found = serde_json::to_value(found).expect("du JSON");
        assert_parity(&found, &case.expected, &case.name);
    }
}

#[test]
fn candidates_answer_through_the_door() {
    let host = TestHost::new();
    let answer = host.ask(serde_json::json!({
        "domain": "family", "type": "candidates",
        "users": [
            { "id": "b", "name": "Zoé", "isDisabled": false, "imageTag": null },
            { "id": "a", "name": "alice", "isDisabled": false, "imageTag": "photo" },
        ],
        "options": { "query": "", "exclude": [], "inFamily": ["a"], "invited": [], "limit": 10 },
    }));
    assert_eq!(answer["status"], "ok", "{answer}");
    let statuses: Vec<&Value> = answer["data"]
        .as_array()
        .expect("une liste")
        .iter()
        .map(|entry| &entry["status"])
        .collect();
    assert_eq!(statuses, vec!["available", "in_family"]);
}
