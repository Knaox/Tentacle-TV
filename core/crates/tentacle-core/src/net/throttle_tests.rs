use serde_json::{Value, json};

use super::*;
use crate::host::testing::TestHost;

fn refused(limit: &str, retry_after: Option<&str>) -> HttpResponse {
    let mut headers = vec![("X-RateLimit-Limit".to_owned(), limit.to_owned())];
    headers.extend(retry_after.map(|seconds| ("Retry-After".to_owned(), seconds.to_owned())));
    HttpResponse {
        status: 429,
        headers,
        body: Vec::new(),
    }
}

/// Un serveur qui refuse une fois avec cette attente, puis répond.
fn refusing_once(seconds: &str) -> TestHost {
    let host = TestHost::with_server_session();
    let (seconds, first) = (seconds.to_owned(), std::cell::Cell::new(true));
    host.http.handle(move |request| {
        if !request.url.contains("/api/") {
            return None;
        }
        if first.replace(false) {
            return Some(Ok(refused("1000", Some(&seconds))));
        }
        Some(Ok(crate::host::testing::json_response(
            200,
            r#"{"Items":[],"data":[]}"#,
        )))
    });
    host
}

fn resume(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "library", "type": "homeResume" }))
}

#[test]
fn only_the_shared_limit_closes_the_way_and_never_longer_than_its_window() {
    assert_eq!(closes_for(&refused("1000", Some("12"))), Some(12_000));
    assert_eq!(closes_for(&refused("1000", None)), Some(60_000));
    assert_eq!(closes_for(&refused("1000", Some("3600"))), Some(60_000));
    assert_eq!(closes_for(&refused("1000", Some("0"))), Some(1_000));
    // Cinq connexions par minute : la route seule est fermée.
    assert_eq!(closes_for(&refused("5", Some("40"))), None);
    let served = HttpResponse {
        status: 200,
        ..refused("1000", Some("40"))
    };
    assert_eq!(closes_for(&served), None);
}

#[test]
fn a_short_wait_is_never_seen() {
    let host = refusing_once("2");
    let answer = resume(&host);
    assert_eq!(answer["status"], "ok", "{answer}");
    assert_eq!(host.elapsed_ms(), 2_000);
}

#[test]
fn a_long_wait_is_a_refusal_with_its_name_and_nothing_more_is_sent_until_then() {
    let host = refusing_once("40");
    let answer = resume(&host);
    assert_eq!(answer, json!({ "status": "refused", "code": REFUSAL_RATE_LIMITED }));
    let sent = host.http.requests().len();
    // Le relais de Jellyfin et les routes du serveur partagent la même limite.
    for intent in [
        json!({ "domain": "library", "type": "homeNextUp" }),
        json!({ "domain": "community", "type": "notificationsUnread" }),
    ] {
        let answer = host.ask(intent);
        assert_eq!(answer["code"], REFUSAL_RATE_LIMITED, "{answer}");
    }
    assert_eq!(host.http.requests().len(), sent, "rien ne part, voie fermée");
    // Il ne reste que quelques secondes : la demande les attend, puis part.
    host.advance(37_000);
    let answer = resume(&host);
    assert_eq!(answer["status"], "ok", "{answer}");
}
