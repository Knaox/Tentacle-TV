//! Les requêtes déléguées : parité avec `pluginClientFetch.ts` (cas communs
//! `core/parity/octave/client-fetch.*.cases.json`), la borne du corps, le flux direct.

use serde_json::{Value, json};

use super::direct_source::{plugin_of_track, with_direct_failed, with_direct_source};
use super::policy::{ClientFetchManifest, allowed_url, check_request, is_declarable_host, read_manifest};
use crate::parity;

fn manifest() -> ClientFetchManifest {
    ClientFetchManifest {
        hosts: vec!["music.example.com".to_owned(), "www.example.com".to_owned()],
        media_hosts: vec!["*.media.example.net".to_owned()],
    }
}

#[test]
fn the_declarable_hosts_are_those_of_typescript() {
    for case in parity::load::<Value, Value>("octave/client-fetch.hosts.cases.json") {
        let host = case.input.as_str().unwrap();
        assert_eq!(Value::Bool(is_declarable_host(host)), case.expected, "{}", case.name);
    }
}

#[test]
fn the_manifests_are_read_like_typescript() {
    for case in parity::load::<Value, Value>("octave/client-fetch.manifest.cases.json") {
        let read = read_manifest(&case.input).map_or(Value::Null, |manifest| json!(manifest));
        parity::assert_same_json(&read, &case.expected, &case.name);
    }
}

#[test]
fn the_allowed_urls_are_those_of_typescript() {
    for case in parity::load::<Value, Value>("octave/client-fetch.url.cases.json") {
        let raw = case.input["raw"].as_str().unwrap();
        let patterns: Vec<String> = serde_json::from_value(case.input["patterns"].clone()).unwrap();
        let allowed = allowed_url(raw, &patterns).map_or(Value::Null, |url| Value::from(url.to_string()));
        assert_eq!(allowed, case.expected, "{}", case.name);
    }
}

#[test]
fn the_requests_are_judged_like_typescript() {
    for case in parity::load::<Value, Value>("octave/client-fetch.check.cases.json") {
        let refusal = check_request(&case.input, &manifest())
            .err()
            .map_or(Value::Null, Value::from);
        assert_eq!(refusal, case.expected, "{}", case.name);
    }
}

#[test]
fn the_body_holds_sixty_four_kibibytes_in_utf8() {
    let post = |body: String| json!({ "method": "POST", "url": "https://music.example.com/a", "body": body });
    assert!(check_request(&post("a".repeat(64 * 1024)), &manifest()).is_ok());
    assert!(check_request(&post("é".repeat(32 * 1024)), &manifest()).is_ok());
    let over = check_request(&post("é".repeat(32 * 1024 + 1)), &manifest());
    assert_eq!(over.err().as_deref(), Some("corps refusé"));
    assert!(check_request(&post("a".repeat(64 * 1024 + 1)), &manifest()).is_err());
}

#[test]
fn a_permitted_request_keeps_its_bounds() {
    let request = json!({ "method": "GET", "url": "https://music.example.com/a", "timeoutMs": 8000, "headers": { "Accept": "x" } });
    let checked = check_request(&request, &manifest()).unwrap();
    assert!(!checked.post);
    assert_eq!(checked.timeout_ms, 8000);
    assert_eq!(checked.max_bytes, 1024 * 1024);
    assert_eq!(checked.headers, vec![("Accept".to_owned(), "x".to_owned())]);
}

const NOW: f64 = 1_000_000.0;
const SERVER: &str = "https://tentacle.example/api/plugins/sillon/music/stream/ytm%3At%3Aabc";
const DIRECT: &str = "https://rr1---sn-x.googlevideo.com/videoplayback?expire=1";

fn source(extra: Value) -> Value {
    let mut source = json!({ "url": SERVER, "origin": "plugin", "complete": false,
        "direct": { "url": DIRECT, "expiresAt": NOW + 3_600_000.0 } });
    source
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    source
}

fn hosts(list: &[&str]) -> impl Fn(&str) -> Option<ClientFetchManifest> {
    let media_hosts: Vec<String> = list.iter().map(|host| (*host).to_owned()).collect();
    move |_| {
        Some(ClientFetchManifest {
            hosts: vec!["x.example.com".to_owned()],
            media_hosts: media_hosts.clone(),
        })
    }
}

#[test]
fn the_declared_direct_stream_is_adopted_with_the_server_as_fallback() {
    let out = with_direct_source(
        &source(json!({})),
        Some("ext:sillon:ytm:t:abc"),
        true,
        hosts(&["*.googlevideo.com"]),
        NOW,
    );
    let expected = json!({ "url": DIRECT, "origin": "plugin", "complete": false, "open": "direct",
        "fallbackUrl": format!("{SERVER}?direct=failed") });
    assert_eq!(out, expected);
}

#[test]
fn the_server_plays_when_the_direct_stream_is_not_safe() {
    let key = Some("ext:sillon:ytm:t:abc");
    let soon = json!({ "direct": { "url": DIRECT, "expiresAt": NOW + 10_000.0 } });
    let plain = json!({ "direct": { "url": "http://rr1.googlevideo.com/x", "expiresAt": null } });
    let forever = json!({ "direct": { "url": DIRECT } });
    let googlevideo = hosts(&["*.googlevideo.com"]);
    let cases = [
        with_direct_source(&source(json!({})), key, false, &googlevideo, NOW),
        with_direct_source(&source(json!({})), key, true, hosts(&["cdn.example.com"]), NOW),
        with_direct_source(&source(soon), key, true, &googlevideo, NOW),
        with_direct_source(&source(json!({ "origin": "library" })), key, true, &googlevideo, NOW),
        with_direct_source(&source(json!({})), Some("jf:123"), true, &googlevideo, NOW),
        with_direct_source(&source(plain), key, true, &googlevideo, NOW),
        // `expiresAt` absent : JavaScript ne la tient pas pour éternelle.
        with_direct_source(&source(forever), key, true, &googlevideo, NOW),
        with_direct_source(&source(json!({})), key, true, |_| None, NOW),
    ];
    for out in cases {
        assert_eq!(out["url"], SERVER);
        assert!(out.get("direct").is_none() && out.get("open").is_none(), "{out}");
    }
    let without = json!({ "url": SERVER, "origin": "plugin" });
    assert_eq!(with_direct_source(&without, key, true, &googlevideo, NOW), without);
}

#[test]
fn the_extension_of_a_track_and_the_failure_signal() {
    assert_eq!(plugin_of_track("ext:sillon:ytm:t:abc"), Some("sillon"));
    assert_eq!(plugin_of_track("jf:1"), None);
    assert_eq!(plugin_of_track("ext::x"), None);
    assert_eq!(
        with_direct_failed("https://h.example/a?b=1").as_deref(),
        Some("https://h.example/a?b=1&direct=failed")
    );
    let replaced = with_direct_failed("https://h.example/a?direct=1&b=2&direct=3");
    assert_eq!(replaced.as_deref(), Some("https://h.example/a?direct=failed&b=2"));
}
