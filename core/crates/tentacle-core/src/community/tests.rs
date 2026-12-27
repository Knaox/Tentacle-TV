//! Ce domaine par la porte : avec un serveur, le relais ; en direct, `no_server`.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("community"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn with_a_server_the_tickets_and_the_bell_are_relayed() {
    let host = TestHost::with_server_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        let body = match (request.method, path.as_str()) {
            (HttpMethod::Get, "/api/tickets/?page=2&limit=5&status=open") => json!({ "results": [{
                "id": "t1", "jellyfinUserId": "u", "username": "Knaoxtest", "subject": "Son absent",
                "category": "bug", "status": "open", "createdAt": "x", "updatedAt": "y", "_count": { "messages": 2 } }],
                "total": 1, "page": 2, "totalPages": 1 }),
            (HttpMethod::Get, "/api/notifications/unread-count") => json!({ "count": 3 }),
            (HttpMethod::Post, "/api/notifications/read-all") => json!({ "success": true }),
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let page = ask(&host, "ticketsList", json!({ "status": "open", "page": 2, "limit": 5 }));
    assert_eq!(page["data"]["results"][0]["subject"], "Son absent", "{page}");
    assert_eq!(page["data"]["results"][0]["_count"]["messages"], 2);
    assert_eq!(ask(&host, "notificationsUnread", json!({}))["data"], 3);
    assert_eq!(ask(&host, "notificationsRead", json!({}))["status"], "ok");
}

#[test]
fn in_direct_mode_nothing_is_asked_of_a_server() {
    let host = TestHost::with_direct_session();
    let reply = ask(&host, "ticketsList", json!({}));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "no_server");
}

/// Cent vingt notifications, la plus récente `n0` ; les non lues sont `n3`, `n70` et `n110`.
fn bell_host(paging: bool) -> TestHost {
    let host = TestHost::with_server_session();
    let declared = if paging { r#""notifications.paging""# } else { "" };
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        &format!(r#"{{"version":"1.60.0","capabilities":[{declared}]}}"#),
    );
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        if path == "/api/notifications/unread-count" {
            return Some(Ok(json_response(200, r#"{"count":3}"#)));
        }
        let query = path.strip_prefix("/api/notifications/?")?;
        let field = |name: &str| query.split('&').find_map(|pair| pair.strip_prefix(name)?.strip_prefix('=').map(str::to_owned));
        let from = field("before").map_or(0, |id| id[1..].parse::<usize>().unwrap() + 1);
        let limit = field("limit").unwrap().parse::<usize>().unwrap().min(50);
        let rows: Vec<Value> = (from..120)
            .take(limit)
            .map(|n| json!({ "id": format!("n{n}"), "type": "library_added", "title": "Un film", "read": ![3, 70, 110].contains(&n),
                "createdAt": "2026-10-01T10:00:00Z" }))
            .collect();
        Some(Ok(json_response(200, &Value::Array(rows).to_string())))
    });
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

fn bell_rows(host: &TestHost, limit: u32, unread_only: bool) -> Vec<String> {
    let reply = ask(
        host,
        "notificationsCenter",
        json!({ "limit": limit, "unreadOnly": unread_only, "finePeriods": true, "tzOffsetMinutes": 60 }),
    );
    let groups = reply["data"]["groups"].as_array().unwrap_or_else(|| panic!("{reply}"));
    let rows = groups.iter().flat_map(|group| group["rows"].as_array().unwrap());
    rows.map(|row| row["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_center_unrolls_beyond_one_page() {
    let host = bell_host(true);
    let ids = bell_rows(&host, 110, false);
    assert_eq!(ids.len(), 110);
    assert_eq!(
        (ids[0].as_str(), ids[50].as_str(), ids[109].as_str()),
        ("n0", "n50", "n109")
    );
    assert_eq!(
        bell_rows(&host, 500, false).len(),
        120,
        "la fin de la liste, sans tourner en rond"
    );
    // Une page suffit : une seule demande, comme avant.
    let before = host
        .http
        .urls()
        .iter()
        .filter(|url| url.contains("/notifications/?"))
        .count();
    bell_rows(&host, 30, false);
    assert_eq!(
        host.http
            .urls()
            .iter()
            .filter(|url| url.contains("/notifications/?"))
            .count(),
        before + 1
    );
}

#[test]
fn unread_only_goes_down_to_the_last_unread() {
    assert_eq!(bell_rows(&bell_host(true), 20, true), ["n3", "n70", "n110"]);
}

#[test]
fn a_server_without_pages_gives_its_latest_and_no_duplicate() {
    let host = bell_host(false);
    assert_eq!(bell_rows(&host, 110, false).len(), 50);
    assert_eq!(bell_rows(&host, 20, true), ["n3"]);
}
