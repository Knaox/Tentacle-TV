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
