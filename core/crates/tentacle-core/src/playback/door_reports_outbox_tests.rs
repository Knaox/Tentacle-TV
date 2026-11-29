//! La file persistée des rapports, éprouvée PAR LA PORTE dans les deux modes :
//! ce que le stockage de l'app porte après chaque geste, et ce qui part au
//! vidage — sur un réseau et un stockage de doublure.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};
use crate::playback::tracking::OUTBOX_KEY;

const STOPPED: &str = "/Sessions/Playing/Stopped";

fn film() -> Value {
    json!({
        "itemId": "film", "mediaSourceId": "source", "isDirectPlay": true, "playSessionId": "session-1",
        "audioStreamIndex": 1, "subtitleStreamIndex": null,
    })
}

fn enable(mode: &Mode) {
    assert_eq!(
        mode.ask(json!({ "type": "configureReportOutbox", "enabled": true })),
        true
    );
}

fn position(mode: &Mode, seconds: f64, paused: bool) {
    mode.ask(json!({ "type": "reportPosition", "seconds": seconds, "isPaused": paused }));
}

/// Le bilan d'un vidage : envoyés, jetés, gardés.
fn tally(data: &Value) -> [f64; 3] {
    ["sent", "dropped", "kept"].map(|field| data[field].as_f64().expect("un bilan de vidage"))
}

fn flush(mode: &Mode) -> [f64; 3] {
    tally(&mode.ask(json!({ "type": "flushReports" })))
}

/// Ce que le stockage de l'app porte sous la clé de la file.
fn stored(mode: &Mode) -> Option<String> {
    mode.host.platform.item(OUTBOX_KEY)
}

fn stored_json(mode: &Mode) -> Value {
    serde_json::from_str(&stored(mode).expect("la file est écrite")).expect("la file est du JSON")
}

fn item_path(item_id: &str) -> String {
    format!("/Users/{TEST_USER_ID}/Items/{item_id}")
}

/// Une entrée telle que le moteur d'avant l'écrivait (`JSON.stringify`).
fn entry(item_id: &str, user_id: &str, device_id: &str, kind: &str, recorded_at: i64, attempts: u32) -> String {
    format!(
        r#""{item_id}":{{"state":{{"itemId":"{item_id}","mediaSourceId":"{item_id}","playMethod":"DirectPlay","positionTicks":1200000000,"isPaused":false}},"owner":{{"userId":"{user_id}","deviceId":"{device_id}"}},"kind":"{kind}","recordedAt":{recorded_at},"attempts":{attempts}}}"#
    )
}

#[test]
fn a_stop_missed_offline_stays_in_the_outbox_and_leaves_at_the_flush() {
    for mode in both_modes() {
        enable(&mode);
        mode.answer(HttpMethod::Post, "/Sessions/Playing", 204, "");
        mode.ask(json!({ "type": "reportStart", "playback": film(), "initialPositionSeconds": 60 }));
        // La position en cours est notée : l'app tuée, elle deviendrait l'arrêt.
        let live_at = mode.host.now_ms();
        position(&mode, 61.0, false);
        let live = &stored_json(&mode)["film"];
        assert_eq!(live["kind"], "live", "{}", mode.name);
        assert_eq!(live["recordedAt"], live_at);
        assert_eq!(
            live["owner"],
            json!({ "userId": TEST_USER_ID, "deviceId": mode.device_id() })
        );
        mode.host.advance(3_000);
        position(&mode, 64.0, false);

        // Hors réseau : l'arrêt est noté AVANT l'envoi, et reste.
        mode.down(HttpMethod::Post, STOPPED);
        let stop_at = mode.host.now_ms();
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": true, "taken": false }), "{}", mode.name);
        let kept = format!(
            r#"{{"film":{{"state":{{"itemId":"film","mediaSourceId":"source","playSessionId":"session-1","playMethod":"DirectPlay","positionTicks":640000000,"isPaused":false,"audioStreamIndex":1,"subtitleStreamIndex":-1,"canSeek":true}},"owner":{{"userId":"{TEST_USER_ID}","deviceId":"{}"}},"kind":"stop","recordedAt":{stop_at},"attempts":0}}}}"#,
            mode.device_id()
        );
        assert_eq!(stored(&mode).as_deref(), Some(kept.as_str()), "{}", mode.name);

        // Toujours hors réseau : le vidage ne jette rien, tout reste.
        assert_eq!(flush(&mode), [0.0, 0.0, 1.0]);
        assert_eq!(stored(&mode).as_deref(), Some(kept.as_str()));

        // Le réseau revient : Jellyfin n'a rien vu depuis, l'arrêt part et sort de la file.
        let asked = mode.sent().len();
        mode.answer(
            HttpMethod::Get,
            &item_path("film"),
            200,
            r#"{"Id":"film","UserData":{"LastPlayedDate":"2026-11-01T10:00:00.0000000Z"}}"#,
        );
        mode.answer(HttpMethod::Post, STOPPED, 204, "");
        assert_eq!(flush(&mode), [1.0, 0.0, 0.0], "{}", mode.name);
        assert_eq!(stored(&mode), None);
        assert_eq!(
            mode.sent()[asked..],
            [
                (format!("GET {}", item_path("film")), String::new()),
                (
                    format!("POST {STOPPED}"),
                    r#"{"ItemId":"film","MediaSourceId":"source","PlaySessionId":"session-1","PositionTicks":640000000}"#
                        .to_owned()
                ),
            ],
            "{}",
            mode.name
        );
        mode.assert_authenticated();
    }
}

#[test]
fn an_outbox_written_by_the_previous_engine_is_read_and_never_sent_stale() {
    for mode in both_modes() {
        let now = mode.host.now_ms();
        let device = mode.device_id();
        let before = format!(
            "{{{},{},{},{},{}}}",
            // L'app tuée en pleine lecture : sa dernière position devient l'arrêt.
            entry("a", TEST_USER_ID, &device, "live", now - 60_000, 0),
            // Jellyfin a vu une lecture du titre DEPUIS : périmé.
            entry("b", TEST_USER_ID, &device, "stop", now - 120_000, 0),
            // Un autre compte : jamais envoyé avec le jeton de celui-ci.
            entry("c", "un-autre-compte", &device, "stop", now - 1_000, 0),
            // Le titre n'existe plus.
            entry("d", TEST_USER_ID, &device, "stop", now - 1_000, 0),
            // Trop de tentatives.
            entry("e", TEST_USER_ID, &device, "stop", now - 1_000, 20),
        );
        mode.host.platform.set_item(OUTBOX_KEY, &before);
        mode.answer(HttpMethod::Get, &item_path("a"), 200, r#"{"Id":"a","UserData":{}}"#);
        let later = r#"{"Id":"b","UserData":{"LastPlayedDate":"2027-01-01T00:00:00.000Z"}}"#;
        mode.answer(HttpMethod::Get, &item_path("b"), 200, later);
        mode.answer(HttpMethod::Get, &item_path("d"), 404, "{}");
        mode.answer(HttpMethod::Post, STOPPED, 204, "");

        // Tant que la file n'est pas demandée, rien ne se vide ni ne se touche.
        assert_eq!(flush(&mode), [0.0, 0.0, 0.0]);
        assert_eq!(stored(&mode).as_deref(), Some(before.as_str()));
        assert!(mode.sent().is_empty(), "{}", mode.name);

        enable(&mode);
        assert_eq!(flush(&mode), [1.0, 4.0, 0.0], "{}", mode.name);
        assert_eq!(stored(&mode), None);
        assert_eq!(
            mode.sent(),
            [
                (format!("GET {}", item_path("a")), String::new()),
                (
                    format!("POST {STOPPED}"),
                    r#"{"ItemId":"a","MediaSourceId":"a","PositionTicks":1200000000}"#.to_owned()
                ),
                (format!("GET {}", item_path("b")), String::new()),
                (format!("GET {}", item_path("d")), String::new()),
            ],
            "{}",
            mode.name
        );
    }
    // Sans session, rien ne part ni ne se jette : la session revenue videra.
    let host = TestHost::new();
    let waiting = format!("{{{}}}", entry("a", TEST_USER_ID, "tv", "stop", host.now_ms(), 0));
    host.platform.set_item(OUTBOX_KEY, &waiting);
    host.ask(json!({ "domain": "playback", "type": "configureReportOutbox", "enabled": true }));
    let reply = host.ask(json!({ "domain": "playback", "type": "flushReports" }));
    assert_eq!(tally(&reply["data"]), [0.0, 0.0, 0.0], "{reply}");
    assert_eq!(host.platform.item(OUTBOX_KEY), Some(waiting));
}

#[test]
fn a_refused_stop_is_counted_and_two_flushes_at_once_are_one() {
    for mode in both_modes() {
        enable(&mode);
        let device = mode.device_id();
        let waiting = format!(
            "{{{}}}",
            entry("a", TEST_USER_ID, &device, "stop", mode.host.now_ms(), 0)
        );
        mode.host.platform.set_item(OUTBOX_KEY, &waiting);
        mode.answer(HttpMethod::Get, &item_path("a"), 204, "");
        mode.answer(HttpMethod::Post, STOPPED, 500, "{}");
        for attempts in 1..=2 {
            assert_eq!(flush(&mode), [0.0, 0.0, 1.0]);
            assert_eq!(stored_json(&mode)["a"]["attempts"], attempts, "{}", mode.name);
        }

        // Jellyfin ne répond plus : deux vidages demandés ensemble n'en font qu'un.
        mode.down(HttpMethod::Get, &item_path("a"));
        let asked = mode.sent().len();
        let replies = Rc::new(RefCell::new(Vec::new()));
        for _ in 0..2 {
            let (core, sink) = (mode.host.core(), replies.clone());
            mode.host.spawn(async move {
                let reply = core.dispatch(r#"{"domain":"playback","type":"flushReports"}"#).await;
                sink.borrow_mut().push(reply);
            });
        }
        mode.host.advance(10_000);
        let replies = replies.borrow();
        assert_eq!(replies.len(), 2, "{}", mode.name);
        assert_eq!(replies[0], replies[1]);
        assert!(replies[0].contains(r#""kept":1"#), "{}", replies[0]);
        // Une seule échelle de reprises (cinq essais), pas deux.
        assert_eq!(mode.sent().len() - asked, 5, "{}", mode.name);
    }
}

#[test]
fn a_live_position_is_noted_as_it_goes_and_the_flush_leaves_it_alone() {
    for mode in both_modes() {
        enable(&mode);
        mode.accept_reports();
        mode.ask(json!({ "type": "reportStart", "playback": film() }));
        let start = mode.host.now_ms();
        let noted = |mode: &Mode| stored_json(mode)["film"].clone();
        position(&mode, 1.0, false);
        assert_eq!(noted(&mode)["recordedAt"], start);
        // Au fil de l'eau : pas plus d'une note toutes les deux secondes.
        mode.host.advance(500);
        position(&mode, 1.5, false);
        assert_eq!(noted(&mode)["recordedAt"], start, "{}", mode.name);
        mode.host.advance(1_500);
        position(&mode, 3.0, false);
        assert_eq!(noted(&mode)["recordedAt"], start + 2_000);
        // Un bord (ici la pause) se note tout de suite.
        mode.host.advance(100);
        position(&mode, 3.1, true);
        let paused = noted(&mode);
        assert_eq!(
            (&paused["recordedAt"], &paused["state"]["isPaused"]),
            (&json!(start + 2_100), &json!(true))
        );
        assert_eq!(paused["state"]["positionTicks"], 31_000_000);

        // Le titre en cours de lecture ne se vide jamais.
        let asked = mode.sent().len();
        assert_eq!(flush(&mode), [0.0, 0.0, 0.0]);
        assert_eq!(mode.sent().len(), asked, "{}", mode.name);
        assert_eq!(noted(&mode)["kind"], "live");

        // L'arrêt pris par Jellyfin sort de la file : plus rien n'attend.
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": true, "taken": true }));
        assert_eq!(stored(&mode), None, "{}", mode.name);

        // La file coupée, plus rien n'est noté.
        mode.ask(json!({ "type": "configureReportOutbox", "enabled": false }));
        mode.ask(json!({ "type": "reportStart" }));
        position(&mode, 9.0, true);
        mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stored(&mode), None, "{}", mode.name);
    }
}
