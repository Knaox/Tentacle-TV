//! La parité du verdict des liens avec le TypeScript (`serverLinks.parity.test.ts`).

use serde_json::Value;

use super::links::{ServerLinksReport, evaluate_server_links, link_host_kind};
use crate::parity;

#[test]
fn host_kinds_match_typescript() {
    for case in parity::load::<Value, Value>("admin/linkHostKind.cases.json") {
        let url = case.input["url"].as_str().unwrap();
        parity::assert_same_json(&Value::from(link_host_kind(url)), &case.expected, &case.name);
    }
}

#[test]
fn verdicts_match_typescript() {
    for case in parity::load::<ServerLinksReport, Value>("admin/serverLinks.cases.json") {
        parity::assert_same_json(&evaluate_server_links(&case.input), &case.expected, &case.name);
    }
}

#[test]
fn an_endpoint_without_the_issues_said_elsewhere_keeps_what_the_probe_found() {
    use super::links_types::{LinkEndpointVerdict, LinkProbe};
    let probe = |result: &str| LinkProbe {
        result: result.to_owned(),
        http_status: None,
        version: None,
        cors: None,
        detail: None,
    };
    let endpoint = LinkEndpointVerdict {
        role: "tentacle",
        url: Some("http://example.test".to_owned()),
        probe: Some(probe("ok")),
        tone: "warning",
        issues: vec!["not-https"],
    };
    // Rien de caché : le verdict tel quel.
    assert_eq!(endpoint.shown_without(&[]).tone, "warning");
    // Son seul souci dit ailleurs : ce que la sonde a trouvé.
    let shown = endpoint.shown_without(&["not-https"]);
    assert_eq!((shown.tone, shown.issues.len()), ("success", 0));
    let unprobed = LinkEndpointVerdict {
        probe: None,
        issues: vec!["not-https", "unverified"],
        ..endpoint
    };
    let shown = unprobed.shown_without(&["not-https"]);
    assert_eq!((shown.tone, shown.issues), ("warning", vec!["unverified"]));
    assert_eq!(unprobed.shown_without(&["not-https", "unverified"]).tone, "neutral");
}
