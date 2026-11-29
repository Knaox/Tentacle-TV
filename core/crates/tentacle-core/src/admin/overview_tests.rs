//! La vue d'ensemble lue par le cœur, sur un faux serveur : les routes de
//! l'ancien web, résumées puis jugées.

use serde_json::json;

use crate::host::HttpMethod::Get;
use crate::host::testing::TestHost;

fn ask(host: &TestHost) -> serde_json::Value {
    host.ask(json!({ "domain": "admin", "type": "overview" }))
}

#[test]
fn a_rejected_key_blocks_and_silences_what_depends_on_jellyfin() {
    let host = TestHost::with_server_session();
    let services = json!({ "jellyfin": { "status": "error", "error": "jellyfin-rejected", "httpStatus": 403, "url": " http://jf:8096 " }, "database": { "status": "ok" } });
    host.http.json(Get, "/api/admin/services", 200, &services.to_string());
    host.http.json(
        Get,
        "/api/admin/jellyfin-key",
        200,
        r#"{"etat":"sansDroits","verifieA":"2026-11-13T22:29:33.967Z"}"#,
    );
    host.http
        .json(Get, "/api/admin/metadata", 200, r#"{"tmdb":{"configured":false}}"#);
    host.http.json(
        Get,
        "/api/admin/server-update",
        200,
        r#"{"current":"1.40.0","latest":{"version":"1.41.0"},"requiredByClients":null,"install":{"runtime":"docker","repository":"ghcr.io/knaox/tentacle-tv","tag":null}}"#,
    );
    host.http.json(
        Get,
        "/api/plugins",
        200,
        r#"[{"name":"Vigie","version":"1.24.1","enabled":true,"serverModule":{"refusal":"sqliteUnsupported"}}]"#,
    );
    host.http
        .json(Get, "/api/preferences/hints", 200, r#"{"dismissed":["adminTmdbKey"]}"#);
    let reply = ask(&host);
    let data = &reply["data"];
    assert_eq!(
        data["attention"]["blocking"][0],
        json!({ "id": "jellyfinKeyRejected", "variant": "no-rights", "items": [] }),
        "{reply}"
    );
    assert_eq!(data["attention"]["blocking"][1]["items"], json!(["Vigie 1.24.1"]));
    assert_eq!(data["attention"]["hidden"][0]["id"], "tmdbKey");
    assert_eq!(data["jellyfinUrl"], "http://jf:8096");
    assert_eq!(data["serverUpdate"]["status"], "advised");
    assert_eq!(data["updateCommands"]["image"], "ghcr.io/knaox/tentacle-tv:latest");
}

#[test]
fn unreadable_routes_are_failures_not_errors() {
    let host = TestHost::with_server_session();
    let reply = ask(&host);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["servicesFailed"], true);
    assert_eq!(reply["data"]["attention"]["blocking"], json!([]));
}

#[test]
fn no_overview_without_a_server() {
    let host = TestHost::with_direct_session();
    assert_eq!(ask(&host)["code"], "no_server");
}
