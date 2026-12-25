//! La lecture partagée et les vues gardées, éprouvées par la porte : une requête pour un survol et son clic, un onglet
//! qui n'attend pas le précédent, une page qui revient du disque — et jamais celle d'un autre.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::pages::{ViewsAnswer, ViewsIntent, handle};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

const ACTIVE: &str = r#"[{"id":"1","pluginId":"demo","name":"Démo",
  "navItems":[{"path":"/recettes","labels":{"fr":"Recettes"}},{"path":"/admin/plugins/demo","admin":true}],
  "views":{"contract":1,"pages":[{"nav":"/recettes","view":"/views/hub"},{"nav":"/admin/plugins/demo","view":"/views/admin"}]}}]"#;
const HUB: &str = "/api/plugins/demo/views/hub";

fn document(title: &str, tab: Option<&str>, refresh: Option<u32>) -> String {
    let state = tab.map_or(json!({}), |tab| json!({ "tab": tab }));
    json!({ "contract": 1, "title": title, "refreshMs": refresh, "state": state, "body": [{ "kind": "text", "text": title }] })
        .to_string()
}

/// Un serveur dont chaque vue répond en `ms`, le titre disant l'onglet demandé.
fn server(ms: u64) -> TestHost {
    server_refusing(ms, Rc::default())
}

/// Le même, qui refuse la vue (403) dès que `refused` le dit.
fn server_refusing(ms: u64, refused: Rc<Cell<bool>>) -> TestHost {
    let host = TestHost::with_server_session();
    let config = r#"{"version":"1.60.0","capabilities":["plugins.views"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host.http.handle(move |request| {
        if !request.url.contains(HUB) {
            return None;
        }
        if refused.get() {
            return Some(Ok(json_response(403, "{}")));
        }
        let tab = ["a", "b"]
            .into_iter()
            .find(|tab| request.url.contains(&format!("tab={tab}")));
        let body = document(&format!("vue {}", tab.unwrap_or("d'entrée")), tab, None);
        Some(Ok(json_response(200, &body)))
    });
    ask(&host, "viewPages", json!({ "lang": "fr", "platform": "desktop" }));
    host.http.latency(&host.time, ms);
    host
}

fn client() -> Value {
    json!({ "lang": "fr", "client": "desktop" })
}

fn ask(host: &TestHost, kind: &str, mut intent: Value) -> Value {
    intent["domain"] = json!("extensions");
    intent["type"] = json!(kind);
    host.ask(intent)
}

fn hub(state: Value) -> Value {
    json!({ "pluginId": "demo", "path": "/views/hub", "state": state, "client": client() })
}

fn intent(kind: &str, mut fields: Value) -> ViewsIntent {
    fields["type"] = json!(kind);
    serde_json::from_value(fields).expect("une intention")
}

type Said = Rc<RefCell<Vec<(&'static str, u64, Result<ViewsAnswer, Refusal>)>>>;

/// Lance une intention sans l'attendre ; sa réponse se range avec l'heure de son arrivée.
fn send(host: &TestHost, name: &'static str, intent: ViewsIntent, said: &Said) -> crate::host::TaskHandle {
    let (context, said, inside): (CoreContext, Said, TestHost) = (host.context(), said.clone(), host.clone());
    host.spawn(async move {
        let answer = handle(&context, intent).await;
        said.borrow_mut().push((name, inside.elapsed_ms(), answer));
    })
}

#[test]
fn a_hover_and_its_click_make_one_request() {
    let host = server(250);
    let said = Said::default();
    let start = host.elapsed_ms();
    send(&host, "survol", intent("viewOpen", hub(json!({}))), &said);
    host.advance(100);
    send(&host, "clic", intent("viewWatch", hub(json!({}))), &said);
    host.advance(400);
    assert_eq!(
        host.http.count(HttpMethod::Get, HUB),
        1,
        "le clic rejoint la requête du survol"
    );
    let said = said.borrow();
    assert_eq!(said.len(), 2);
    assert!(said.iter().all(|(_, at, answer)| answer.is_ok() && at - start <= 260));
    // Et rouverte dans la foulée : aucune requête de plus.
    drop(said);
    ask(&host, "viewWatch", hub(json!({})));
    assert_eq!(host.http.count(HttpMethod::Get, HUB), 1);
    host.advance(super::RECENT_MS as u64);
    ask(&host, "viewWatch", hub(json!({})));
    assert_eq!(
        host.http.count(HttpMethod::Get, HUB),
        2,
        "passé le délai, elle se relit"
    );
}

#[test]
fn a_request_stops_with_the_last_one_who_waited_for_it() {
    let host = server(250);
    let said = Said::default();
    let hover = send(&host, "survol", intent("viewOpen", hub(json!({}))), &said);
    let click = send(&host, "clic", intent("viewWatch", hub(json!({}))), &said);
    host.advance(50);
    hover.cancel();
    host.advance(400);
    assert_eq!(said.borrow().len(), 1, "l'autre l'a eue quand même");
    drop(click);
    let alone = send(&host, "seul", intent("viewOpen", hub(json!({ "tab": "a" }))), &said);
    host.advance(50);
    alone.cancel();
    let alive = host.alive_tasks();
    host.advance(1_000);
    assert!(host.alive_tasks() <= alive);
    let kept = ask(&host, "viewKept", hub(json!({ "tab": "a" })));
    assert_eq!(kept["data"], Value::Null, "abandonnée, elle n'a rien laissé");
}

#[test]
fn a_tab_does_not_wait_for_the_one_before_it_and_the_last_one_wins() {
    let host = server(250);
    let watched = ask(&host, "viewWatch", hub(json!({})));
    let handle = watched["data"]["handle"].clone();
    let said = Said::default();
    let start = host.elapsed_ms();
    let tab = |tab: &str| intent("viewRestate", json!({ "handle": handle, "state": { "tab": tab } }));
    send(&host, "a", tab("a"), &said);
    host.advance(100);
    send(&host, "b", tab("b"), &said);
    host.advance(600);
    let arrived = said
        .borrow()
        .iter()
        .find(|(name, ..)| *name == "b")
        .map(|(_, at, _)| at - start);
    assert!(arrived.is_some_and(|at| at <= 360), "b n'attend pas a : {arrived:?}");
    // La surveillance est à l'onglet b : une relecture le demande.
    ask(&host, "viewRefresh", json!({ "handle": handle }));
    assert!(host.http.last().expect("une requête").url.contains("tab=b"));
}

#[test]
fn a_gesture_makes_what_was_just_read_stale() {
    let host = server(0);
    host.http
        .json(HttpMethod::Post, "/api/plugins/demo/cuire", 200, r#"{"ok":true}"#);
    ask(&host, "viewWatch", hub(json!({})));
    let action =
        json!({ "kind": "call", "method": "POST", "path": "/cuire", "params": {}, "body": {}, "after": "refresh" });
    ask(
        &host,
        "viewCall",
        json!({ "pluginId": "demo", "action": action, "values": {}, "client": client() }),
    );
    ask(&host, "viewWatch", hub(json!({})));
    assert_eq!(host.http.count(HttpMethod::Get, HUB), 2);
}

#[test]
fn a_view_read_again_unchanged_costs_nothing() {
    let host = TestHost::with_server_session();
    let config = r#"{"version":"1.60.0","capabilities":["plugins.views"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    let title = Rc::new(RefCell::new("un".to_owned()));
    let said = title.clone();
    host.http.handle(move |request| {
        if !request.url.contains(HUB) {
            return None;
        }
        let etag = format!("W/\"{}\"", said.borrow());
        if request.header_value("If-None-Match") == Some(etag.as_str()) {
            return Some(Ok(json_response(304, "")));
        }
        let mut response = json_response(200, &document(&said.borrow(), None, Some(5_000)));
        response.headers.push(("etag".to_owned(), etag));
        Some(Ok(response))
    });
    let updates = Rc::new(Cell::new(0));
    let (seen, lost) = (updates.clone(), Rc::new(Cell::new(false)));
    let gone = lost.clone();
    host.core().subscribe(move |event| {
        seen.set(seen.get() + u32::from(event.contains("viewUpdated")));
        gone.set(gone.get() || event.contains("viewLost"));
    });
    ask(&host, "viewWatch", hub(json!({})));
    host.advance(11_000);
    assert_eq!(host.http.count(HttpMethod::Get, HUB), 3, "elle se relit à son rythme");
    assert_eq!(
        (updates.get(), lost.get()),
        (0, false),
        "304 : rien de neuf, rien de perdu"
    );
    "deux".clone_into(&mut title.borrow_mut());
    host.advance(5_000);
    assert_eq!(updates.get(), 1);
}

#[test]
fn a_view_already_seen_comes_back_from_the_device_and_leaves_with_its_session() {
    let host = server(0);
    ask(&host, "viewWatch", hub(json!({ "tab": "a" })));
    assert_eq!(
        ask(&host, "viewKept", hub(json!({ "tab": "a" })))["data"],
        Value::Null,
        "pas pendant l'image"
    );
    host.advance(1_000);
    let kept = ask(&host, "viewKept", hub(json!({ "tab": "a" })));
    assert_eq!(kept["data"]["title"], "vue a");
    let other = json!({ "pluginId": "demo", "path": "/views/hub", "state": { "tab": "a" }, "client": { "lang": "en", "client": "desktop" } });
    assert_eq!(
        ask(&host, "viewKept", other)["data"],
        Value::Null,
        "ses mots sont dans une langue"
    );
    host.ask(json!({ "domain": "session", "type": "logout" }));
    host.advance(1_000);
    assert_eq!(ask(&host, "viewKept", hub(json!({ "tab": "a" })))["data"], Value::Null);
    let rows = host.context().storage.run(|db| {
        db.query_row("SELECT COUNT(*) FROM extensions_kept_views", [], |row| {
            row.get::<_, i64>(0)
        })
    });
    assert_eq!(rows.ok(), Some(0), "rien ne reste après la déconnexion");
}

#[test]
fn a_view_the_account_lost_is_forgotten() {
    let refused = Rc::new(Cell::new(false));
    let host = server_refusing(0, refused.clone());
    ask(&host, "viewOpen", hub(json!({})));
    host.advance(1_000);
    assert_eq!(ask(&host, "viewKept", hub(json!({})))["data"]["title"], "vue d'entrée");
    refused.set(true);
    assert_eq!(ask(&host, "viewOpen", hub(json!({})))["code"], "view_forbidden");
    assert_eq!(ask(&host, "viewKept", hub(json!({})))["data"], Value::Null);
}

#[test]
fn the_pages_come_back_before_the_server_answers() {
    let host = server(0);
    let context = host.context();
    let kept = ask(&host, "viewPagesKept", json!({ "lang": "fr", "platform": "desktop" }));
    assert_eq!(kept["data"]["pages"][0]["nav"], "/recettes");
    assert_eq!(kept["data"]["nav"][0]["label"], "Recettes");
    // Une extension retirée : la liste relue l'emporte, et ses vues partent de l'appareil.
    ask(&host, "viewOpen", hub(json!({})));
    host.advance(1_000);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, "[]");
    ask(&host, "viewPages", json!({ "lang": "fr", "platform": "desktop" }));
    let rows = context.storage.run(|db| {
        db.query_row(
            "SELECT COUNT(*) FROM extensions_kept_views WHERE plugin <> ''",
            [],
            |row| row.get::<_, i64>(0),
        )
    });
    assert_eq!(rows.ok(), Some(0));
}

#[test]
fn a_full_disk_changes_nothing_on_screen() {
    let host = server(0);
    // Toute écriture est refusée, comme sur un disque plein.
    let refusing = host
        .context()
        .storage
        .run(|db| db.execute_batch("PRAGMA query_only = ON;"));
    assert!(refusing.is_ok());
    let opened = ask(&host, "viewWatch", hub(json!({})));
    assert_eq!(opened["data"]["view"]["title"], "vue d'entrée");
    host.advance(1_000);
    assert_eq!(ask(&host, "viewKept", hub(json!({})))["data"], Value::Null);
    assert_eq!(
        ask(&host, "viewOpen", hub(json!({ "tab": "b" })))["data"]["title"],
        "vue b"
    );
}
