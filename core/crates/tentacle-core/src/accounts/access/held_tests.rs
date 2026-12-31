//! Le compte bloqué, tenu : ses trois sources, sa relecture, sa levée — et la page qu'il donne.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::accounts::access::ZoneSpec;
use crate::accounts::access::page::{AccountAccessAction, compose};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_EPOCH_MS, TestHost};

const CONFIG: &str = r#"{"version":"1.61.0","capabilities":["account.access"]}"#;
const HOUR: i64 = 3_600_000;

/// Les pages dites par `accounts/access`, dans l'ordre.
fn told_pages(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "accounts" && event["type"] == "access" {
            sink.borrow_mut().push(event["page"].clone());
        }
    });
    heard
}

fn closed_until(opening: i64) -> Value {
    json!({ "state": "outsideSchedule", "nextOpening": opening,
        "schedules": [{ "dayOfWeek": "Everyday", "startHour": 8.0, "endHour": 20.0 }] })
}

/// Un serveur qui déclare la capacité, et ce que sa route d'état répond.
fn served(state: &Value) -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/config", 200, CONFIG);
    host.http
        .json(HttpMethod::Get, ACCOUNT_ACCESS_ROUTE, 200, &state.to_string());
    let heard = told_pages(&host);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    (host, heard)
}

fn reads(host: &TestHost) -> usize {
    host.http
        .requests()
        .iter()
        .filter(|request| request.url.ends_with(ACCOUNT_ACCESS_ROUTE))
        .count()
}

#[test]
fn the_route_is_read_once_per_session() {
    let (host, heard) = served(&json!({ "state": "allowed" }));
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    assert_eq!((reads(&host), heard.borrow().len()), (1, 0));
}

#[test]
fn outside_its_hours_the_page_lifts_by_itself_at_the_opening() {
    let opening = TEST_EPOCH_MS + 60_000;
    let (host, heard) = served(&closed_until(opening));
    assert_eq!(heard.borrow()[0]["state"], "outsideSchedule");
    host.http
        .json(HttpMethod::Get, ACCOUNT_ACCESS_ROUTE, 200, r#"{"state":"allowed"}"#);
    let everything: Rc<RefCell<usize>> = Rc::default();
    let sink = everything.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "freshness" && event["type"] == "everything" {
            *sink.borrow_mut() += 1;
        }
    });
    host.advance(62_000);
    assert_eq!(heard.borrow().last(), Some(&Value::Null));
    assert_eq!(*everything.borrow(), 1, "tout ce qui se montre se relit");
    // Levée : plus rien ne se relit.
    let before = reads(&host);
    host.advance(3_600_000);
    assert_eq!(reads(&host), before);
}

#[test]
fn a_blocked_account_is_reread_every_five_minutes_and_never_behind() {
    let (host, _) = served(&json!({ "state": "disabled" }));
    let first = reads(&host);
    host.advance(ACCESS_RECHECK_MAX_MS);
    assert_eq!(reads(&host), first + 1);
    let active = |on: bool| host.ask(json!({ "domain": "session", "type": "appActive", "active": on }));
    active(false);
    host.advance(4 * ACCESS_RECHECK_MAX_MS);
    assert_eq!(reads(&host), first + 1, "app derrière, rien ne part");
    active(true);
    host.settle();
    assert_eq!(reads(&host), first + 2, "au retour, l'état se relit tout de suite");
}

#[test]
fn any_refused_request_says_it() {
    let (host, heard) = served(&json!({ "state": "allowed" }));
    host.http.json(
        HttpMethod::Get,
        "/api/preferences/hints",
        403,
        r#"{"error":"account_access","state":"disabled","lockedOut":true}"#,
    );
    host.http.json(
        HttpMethod::Get,
        ACCOUNT_ACCESS_ROUTE,
        200,
        r#"{"state":"disabled","lockedOut":true}"#,
    );
    host.ask(json!({ "domain": "accounts", "type": "hints" }));
    host.settle();
    assert_eq!(*heard.borrow(), [json!({ "state": "disabled", "lockedOut": true })]);
}

#[test]
fn a_dead_token_behind_the_page_asks_to_sign_in_again() {
    let (host, heard) = served(&json!({ "state": "disabled" }));
    host.http.json(HttpMethod::Get, ACCOUNT_ACCESS_ROUTE, 401, "{}");
    host.advance(ACCESS_RECHECK_MAX_MS);
    assert_eq!(heard.borrow().last().unwrap(), &json!({ "state": "reconnect" }));
    let before = reads(&host);
    host.advance(4 * ACCESS_RECHECK_MAX_MS);
    assert_eq!(reads(&host), before, "il n'y a plus rien à relire");
}

fn accepts_the_token(host: &TestHost) {
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
}

#[test]
fn the_channel_says_it_and_reopens_once_it_is_lifted() {
    let (host, heard) = served(&json!({ "state": "allowed" }));
    accepts_the_token(&host);
    host.ask(json!({ "domain": "library", "type": "liveStart" }));
    host.settle();
    let mut blocked = closed_until(TEST_EPOCH_MS + HOUR);
    blocked["type"] = json!("account:access");
    host.sockets.last().unwrap().server_sends(&blocked.to_string());
    host.settle();
    assert_eq!(heard.borrow().last().unwrap()["state"], "outsideSchedule");
    // Le serveur ferme, puis refuse la socket suivante.
    host.sockets.serve(|_| {
        vec![r#"{"type":"auth_error","reason":"account_access","state":"outsideSchedule","schedules":[],"nextOpening":null}"#.to_owned()]
    });
    host.sockets.last().unwrap().server_closes(ACCOUNT_CLOSED);
    host.advance(2_000);
    let refused = host.sockets.attempts().len();
    accepts_the_token(&host);
    host.http
        .json(HttpMethod::Get, ACCOUNT_ACCESS_ROUTE, 200, r#"{"state":"allowed"}"#);
    host.advance(ACCESS_RECHECK_MAX_MS);
    assert_eq!(heard.borrow().last(), Some(&Value::Null));
    assert_eq!(
        host.sockets.attempts().len(),
        refused + 1,
        "le canal se rouvre, une fois"
    );
}

const ACCOUNT_CLOSED: u16 = crate::accounts::access::ACCOUNT_ACCESS_CLOSE_CODE;

#[test]
fn a_server_that_does_not_know_blocks_nobody() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.23.0","capabilities":[]}"#,
    );
    let heard = told_pages(&host);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    assert_eq!((reads(&host), heard.borrow().len()), (0, 0));
}

#[test]
fn signing_out_takes_the_page_away() {
    let (host, heard) = served(&json!({ "state": "disabled" }));
    host.http.json(HttpMethod::Post, "/api/auth/logout", 200, "{}");
    host.ask(json!({ "domain": "session", "type": "logout" }));
    assert_eq!(heard.borrow().last(), Some(&Value::Null));
    assert_eq!(page(&host.context()), None);
}

#[test]
fn the_page_is_ready_to_draw() {
    // Le 1er janvier 2027 (un vendredi), 6 h UTC : 7 h à Paris ; ouverture le samedi à 8 h 30.
    let now = 1_798_783_200_000.0;
    let paris = ZoneSpec {
        offset_minutes: 60.0,
        changes: Vec::new(),
    };
    let state = json!({ "state": "outsideSchedule", "nextOpening": now + 25.5 * 3_600_000.0,
        "schedules": [{ "dayOfWeek": "Saturday", "startHour": 8.5, "endHour": 24.0 }] });
    let page = AccountAccessPage::Blocked(blocked_of(&state).unwrap());
    let view = compose(&page, false, now, &paris, "fr").unwrap();
    assert_eq!(view.title_key, "outsideSchedule.title");
    assert_eq!(view.hours[0].day_key, "days.Saturday");
    assert_eq!(
        (view.hours[0].from.as_deref(), view.hours[0].to.as_deref()),
        (Some("08:30"), None)
    );
    let reopening = view.reopening.unwrap();
    assert_eq!(
        (reopening.key.as_str(), reopening.time.as_str(), reopening.day.as_str()),
        ("reopening.tomorrow", "08:30", "samedi")
    );
    assert_eq!(view.footer_key, Some("footer"));
    assert_eq!(
        view.actions,
        [AccountAccessAction::SignOut, AccountAccessAction::ChangeServer]
    );
    let english = compose(&page, true, now, &paris, "en").unwrap();
    assert_eq!(english.hours[0].from.as_deref(), Some("08:30 AM"));
    assert_eq!(english.reopening.unwrap().day, "Saturday");
    assert_eq!(
        english.actions,
        [AccountAccessAction::SwitchProfile, AccountAccessAction::SignOut]
    );
    let gone = AccountAccessPage::Reconnect(ReconnectPage::default());
    let again = compose(&gone, false, now, &paris, "fr").unwrap();
    assert_eq!((again.title_key.as_str(), again.footer_key), ("reconnect.title", None));
}
