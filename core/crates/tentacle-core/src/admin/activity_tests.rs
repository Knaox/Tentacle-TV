//! Les tuiles de la vue d'ensemble, transcrites d'`overviewSummary.test.ts`
//! (apps/web, gelé : aucun test de parité ne peut s'y poser).

use serde_json::{Value, json};

use super::activity::*;

fn to_json<T: serde::Serialize>(value: T) -> Value {
    serde_json::to_value(value).unwrap()
}

#[test]
fn services_read_like_the_web() {
    let health = read_services_health(&json!({
        "jellyfin": { "status": "connected", "version": "10.10.7", "url": "http://jf:8096" },
        "database": { "status": "connected", "version": "11.4.4-MariaDB-ubu2404", "fromEnv": true },
    }));
    assert_eq!(
        to_json(health),
        json!({ "jellyfin": { "state": "connected", "version": "10.10.7" }, "database": { "state": "connected", "version": "MariaDB 11.4.4" } })
    );
    let sqlite = read_services_health(
        &json!({ "jellyfin": { "status": "connected", "version": "10.11.0" }, "database": { "status": "connected", "version": "3.46.0", "engine": "sqlite" } }),
    );
    assert_eq!(
        to_json(sqlite.unwrap().database),
        json!({ "state": "connected", "version": "SQLite 3.46.0" })
    );
    let down = read_services_health(
        &json!({ "jellyfin": { "status": "connected" }, "database": { "status": "error", "version": "", "engine": "sqlite" } }),
    );
    assert_eq!(
        to_json(down.unwrap().database),
        json!({ "state": "error", "version": null })
    );
    let none = read_services_health(
        &json!({ "jellyfin": { "status": "disconnected", "version": "" }, "database": { "status": "disconnected" } }),
    )
    .unwrap();
    assert_eq!(
        to_json(none.jellyfin),
        json!({ "state": "not_configured", "version": null })
    );
    assert_eq!(none.database.state, "not_configured");
    let odd = read_services_health(&json!({ "jellyfin": { "status": "error" }, "database": { "status": "starting" } }))
        .unwrap();
    assert_eq!((odd.jellyfin.state, odd.database.state), ("error", "unknown"));
    assert!(
        read_services_health(&Value::Null).is_none() && read_services_health(&json!({ "jellyfin": "ok" })).is_none()
    );
    assert_eq!(format_database_version("8.0.36", None), "MySQL 8.0.36");
    assert_eq!(format_database_version("beta", None), "beta");
}

#[test]
fn tiles_count_like_the_web() {
    let accounts = summarize_accounts(&json!([
        { "id": "a", "isAdministrator": true, "isDisabled": false },
        { "id": "b", "isAdministrator": false, "isDisabled": true },
        { "id": "c", "isAdministrator": false, "isDisabled": false },
    ]));
    assert_eq!(to_json(accounts), json!({ "total": 3, "admins": 1, "disabled": 1 }));
    assert!(summarize_accounts(&json!({ "message": "Jellyfin non configuré" })).is_none());
    let now = crate::family::iso_date::js_date_parse("2026-09-26T12:00:00Z").unwrap();
    let invites = summarize_invites(
        &json!([
            { "maxUses": 3, "currentUses": 1, "expiresAt": "2026-09-27T12:00:00Z" },
            { "maxUses": 1, "currentUses": 0, "expiresAt": null },
            { "maxUses": 2, "currentUses": 2, "expiresAt": null },
            { "maxUses": 5, "currentUses": 0, "expiresAt": "2026-09-25T12:00:00Z" },
        ]),
        now,
    );
    assert!(crate::parity::same_json(
        &to_json(invites),
        &json!({ "active": 2, "seatsLeft": 3 })
    ));
    let exact = summarize_invites(
        &json!([{ "maxUses": 1, "currentUses": 0, "expiresAt": "2026-09-26T12:00:00Z" }]),
        now,
    );
    assert_eq!(exact.unwrap().active, 1);
    let plugins = summarize_plugins(
        &json!([{ "id": "1", "pluginId": "seer" }, { "id": "2", "pluginId": "vigie", "restartRequired": true }]),
        Some(&json!([
            { "pluginId": "seer", "installed": true, "updateAvailable": true },
            { "pluginId": "vigie", "installed": true, "updateAvailable": false },
            { "pluginId": "autre", "installed": false, "updateAvailable": true },
        ])),
    );
    assert_eq!(
        to_json(plugins),
        json!({ "installed": 2, "updates": 1, "restartRequired": 1 })
    );
    assert_eq!(
        to_json(summarize_plugins(&json!([{ "id": "1" }]), None)),
        json!({ "installed": 1, "updates": null, "restartRequired": 0 })
    );
    let sessions = summarize_sessions(&json!({ "sessions": [
        { "id": "1", "nowPlaying": { "id": "x" }, "isPaused": false },
        { "id": "2", "nowPlaying": { "id": "y" }, "isPaused": true },
        { "id": "3", "nowPlaying": null, "isPaused": false },
    ], "groups": [{ "groupId": "g" }] }));
    assert_eq!(to_json(sessions), json!({ "playing": 2, "paused": 1, "groups": 1 }));
    let downloads = summarize_downloads(
        &json!([{ "id": "a", "enableContentDownloading": true }, { "id": "b", "enableContentDownloading": false }]),
    );
    assert_eq!(to_json(downloads), json!({ "allowed": 1, "total": 2 }));
    assert_eq!(
        ticket_total(&json!({ "results": [], "total": 4, "page": 1, "totalPages": 4 })),
        Some(4.0)
    );
    assert_eq!(ticket_total(&Value::Null), None);
}
