//! Les comptes liés (`LinkedAccounts.tsx`), PAR LA PORTE : l'état lu chez le serveur, et chaque
//! geste (lier TMDB, délier, resynchroniser) rend l'état relu. Sans serveur : refusé.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("accounts");
    host.ask(intent)
}

#[test]
fn the_linked_accounts_are_read_and_each_gesture_rereads_them() {
    let host = TestHost::with_server_session();
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = seen.clone();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        log.borrow_mut().push(format!("{:?} {path}", request.method));
        let body = match (request.method, path.as_str()) {
            (HttpMethod::Get, "/api/external/accounts") => json!({
                "tmdb": { "configured": true, "linked": false },
                "sync": { "synced": 12, "pending": 1, "failed": 2 }
            }),
            (_, "/api/external/tmdb/guest-session") => json!({ "guestSessionId": "g" }),
            (HttpMethod::Post, "/api/external/resync") => json!({ "requeued": 2 }),
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let read = ask(&host, json!({ "type": "linkedAccounts" }));
    assert_eq!(read["status"], "ok", "{read}");
    assert_eq!(
        read["data"]["accounts"],
        json!({ "tmdbConfigured": true, "tmdbLinked": false, "synced": 12.0, "pending": 1.0, "failed": 2.0 })
    );
    let linked = ask(&host, json!({ "type": "linkTmdb", "link": true }));
    assert_eq!(linked["status"], "ok", "{linked}");
    let resynced = ask(&host, json!({ "type": "resyncRatings" }));
    assert_eq!(resynced["data"]["accounts"]["failed"], 2.0, "{resynced}");
    let asked = seen.borrow().join(" | ");
    assert!(asked.contains("Post /api/external/tmdb/guest-session"), "{asked}");
    assert!(asked.contains("Post /api/external/resync"), "{asked}");
}

#[test]
fn without_a_server_the_linked_accounts_are_refused() {
    let host = TestHost::with_direct_session();
    let read = ask(&host, json!({ "type": "linkedAccounts" }));
    assert_eq!(read["status"], "refused", "{read}");
}
