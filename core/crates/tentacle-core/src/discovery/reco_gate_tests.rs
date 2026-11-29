//! D-45 : aucun titre hors bibliothèque sans extension de demande qui déclare `titles`.

use serde_json::{Value, json};

use super::*;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const VIGIE: &str = r#"[{"pluginId":"seer","name":"Vigie","configEnabled":true,"titles":{"state":"/titles/state"}}]"#;

fn view(host: &TestHost) -> Value {
    let reply = host.ask(json!({ "domain": "discovery", "type": "recoPageView" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

/// La page du serveur (`core/contract/tentacle/reco_page.ok.json` : une rangée, un titre HORS
/// bibliothèque, à la une), servie à toute demande de la page.
fn served(host: &TestHost) {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contract/tentacle/reco_page.ok.json");
    let recorded: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let body = recorded["body"].to_string();
    host.http.handle(move |request| {
        path_and_query(&request.url)
            .starts_with("/api/reco/page")
            .then(|| Ok(json_response(200, &body)))
    });
}

#[test]
fn the_page_keeps_only_library_titles_and_drops_an_outside_featured() {
    let mut page = json!({
        "rows": [
            { "key": "forYou", "items": [
                { "key": "movie:1", "jellyfinItemId": "m1" },
                { "key": "movie:2", "jellyfinItemId": null },
                { "key": "movie:3", "jellyfinItemId": "" },
                { "key": "movie:4" }
            ] },
            { "key": "trendingNow", "items": [{ "key": "movie:5" }] }
        ],
        "featured": { "item": { "key": "movie:5" }, "rowKey": "trendingNow" }
    });
    library_only(&mut page);
    assert_eq!(
        page["rows"][0]["items"],
        json!([{ "key": "movie:1", "jellyfinItemId": "m1" }])
    );
    assert_eq!(page["rows"][1]["items"], json!([]));
    assert!(page.get("featured").is_none(), "la une hors bibliothèque cède sa place");

    let mut kept = json!({ "rows": [], "featured": { "item": { "key": "movie:1", "jellyfinItemId": "m1" } } });
    library_only(&mut kept);
    assert_eq!(kept["featured"]["item"]["jellyfinItemId"], "m1");
    // Une une donnée par sa seule clé, portée par un titre de la bibliothèque : elle reste.
    let mut by_key = json!({
        "rows": [{ "key": "forYou", "items": [{ "key": "movie:1", "jellyfinItemId": "m1" }] }],
        "featured": { "item": { "key": "movie:1" } }
    });
    library_only(&mut by_key);
    assert_eq!(by_key["featured"]["item"]["key"], "movie:1");
}

#[test]
fn without_a_request_extension_the_server_page_shows_nothing_outside_the_library() {
    let host = TestHost::with_server_session();
    served(&host);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
    let page = view(&host);
    assert_eq!(
        page["rows"],
        json!([]),
        "la seule rangée ne portait qu'un titre hors bibliothèque"
    );
    assert_eq!(page["spotlight"], Value::Null);
}

#[test]
fn an_unreadable_extension_list_closes_the_door() {
    let host = TestHost::with_server_session();
    served(&host);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 500, "{}");
    assert_eq!(view(&host)["rows"], json!([]));
}

#[test]
fn an_active_request_extension_lets_them_show_and_the_answer_is_kept() {
    let host = TestHost::with_server_session();
    served(&host);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, VIGIE);
    let page = view(&host);
    assert_eq!(page["rows"][0]["items"][0]["key"], "movie:603");
    assert_eq!(page["spotlight"]["choices"][0]["key"], "movie:603");
    view(&host);
    assert_eq!(
        host.http.count(HttpMethod::Get, "/api/plugins/active"),
        1,
        "gardée pour la session"
    );
}

/// Un serveur qui déclare (ou non) `reco.trending`, et la préférence `reco` du compte.
fn trending_server(declared: bool, prefs: &str) -> TestHost {
    let host = TestHost::with_server_session();
    let capabilities = if declared { r#""reco.trending""# } else { "" };
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &format!(r#"{{"version":"1.51.0","capabilities":[{capabilities}]}}"#),
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(HttpMethod::Get, "/api/preferences/reco", 200, prefs);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
    served(&host);
    host
}

fn asked_trending(host: &TestHost) -> bool {
    view(host);
    host.http
        .urls()
        .iter()
        .any(|url| url.contains("/api/reco/page") && url.contains("trendingNow=1"))
}

#[test]
fn the_trending_head_is_asked_when_the_server_declares_it_and_the_account_keeps_it() {
    assert!(
        asked_trending(&trending_server(true, "{}")),
        "préférence absente : allumée"
    );
    let kept = r#"{"stored":true,"vigieAvailable":false,"settings":{"trendingNow":true}}"#;
    assert!(asked_trending(&trending_server(true, kept)));
    let cut = r#"{"stored":true,"vigieAvailable":false,"settings":{"trendingNow":false}}"#;
    assert!(!asked_trending(&trending_server(true, cut)));
    let old = trending_server(false, "{}");
    assert!(
        !asked_trending(&old),
        "un serveur qui ne la déclare pas : la requête d'avant"
    );
    let reads = old.http.count(HttpMethod::Get, "/api/preferences/reco");
    assert!(reads <= 1, "le filtre de plateformes seul lit le document ({reads})");
}
