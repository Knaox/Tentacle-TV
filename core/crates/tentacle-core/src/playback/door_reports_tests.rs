//! Le suivi de lecture envoyé à Jellyfin, éprouvé PAR LA PORTE dans les deux
//! modes : ce qui part, quand, vers quelle route, avec quel corps — relevé sur
//! un réseau de doublure.

use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use crate::host::HttpMethod;

fn film() -> Value {
    json!({
        "itemId": "film", "mediaSourceId": "source", "isDirectPlay": true, "playSessionId": "session-1",
        "audioStreamIndex": 1, "subtitleStreamIndex": null,
    })
}

fn start(mode: &Mode, playback: Value, at: f64) -> Value {
    mode.ask(json!({ "type": "reportStart", "playback": playback, "initialPositionSeconds": at }))
}

fn position(mode: &Mode, seconds: f64, paused: bool) -> Value {
    mode.ask(json!({ "type": "reportPosition", "seconds": seconds, "isPaused": paused }))
}

fn kill_line(mode: &Mode, play_session_id: &str) -> String {
    format!(
        "DELETE /Videos/ActiveEncodings?deviceId={}&playSessionId={play_session_id}",
        mode.device_id()
    )
}

#[test]
fn a_playback_is_reported_from_its_start_to_its_stop() {
    for mode in both_modes() {
        mode.accept_reports();
        let idle_tasks = mode.host.alive_tasks();
        let started = start(&mode, film(), 12.0);
        assert_eq!(
            started,
            json!({ "started": true, "taken": true, "described": { "previousStop": null, "tracksEdge": null } }),
            "{}",
            mode.name
        );
        // Une position ne part pas : le battement la portera.
        assert_eq!(position(&mode, 15.0, false)["edge"], Value::Null);
        assert_eq!(mode.sent().len(), 1, "{}", mode.name);
        mode.host.advance(10_000);
        // Une pause est un BORD — rendu à l'hôte, pour le canal de session.
        assert_eq!(position(&mode, 20.5, true)["edge"], "pause");
        mode.host.advance(10_000);
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": true, "taken": true }), "{}", mode.name);
        // Plus de battement après l'arrêt.
        mode.host.advance(60_000);

        // Les corps, à l'octet : ceux que `JSON.stringify` écrivait.
        let expected = [
            (
                "POST /Sessions/Playing".to_owned(),
                r#"{"ItemId":"film","MediaSourceId":"source","PlaySessionId":"session-1","CanSeek":true,"PlayMethod":"DirectPlay","AudioStreamIndex":1,"SubtitleStreamIndex":-1,"PositionTicks":120000000,"IsPaused":false}"#,
            ),
            (
                "POST /Sessions/Playing/Progress".to_owned(),
                r#"{"ItemId":"film","MediaSourceId":"source","PlaySessionId":"session-1","PositionTicks":150000000,"IsPaused":false,"CanSeek":true,"PlayMethod":"DirectPlay","AudioStreamIndex":1,"SubtitleStreamIndex":-1}"#,
            ),
            (
                "POST /Sessions/Playing/Progress".to_owned(),
                r#"{"ItemId":"film","MediaSourceId":"source","PlaySessionId":"session-1","PositionTicks":205000000,"IsPaused":true,"CanSeek":true,"PlayMethod":"DirectPlay","AudioStreamIndex":1,"SubtitleStreamIndex":-1}"#,
            ),
            (kill_line(&mode, "session-1"), ""),
            (
                "POST /Sessions/Playing/Stopped".to_owned(),
                r#"{"ItemId":"film","MediaSourceId":"source","PlaySessionId":"session-1","PositionTicks":205000000}"#,
            ),
        ];
        let sent = mode.sent();
        assert_eq!(sent.len(), expected.len(), "{} : {sent:?}", mode.name);
        for ((line, body), (expected_line, expected_body)) in sent.iter().zip(&expected) {
            assert_eq!((line, body.as_str()), (expected_line, *expected_body), "{}", mode.name);
        }
        mode.assert_authenticated();
        assert_eq!(
            mode.host.alive_tasks(),
            idle_tasks,
            "{} : le battement s'est éteint",
            mode.name
        );
    }
}

#[test]
fn a_seek_is_reported_at_once_and_the_heartbeat_restarts_from_it() {
    for mode in both_modes() {
        mode.accept_reports();
        // Un transcodage sans source ni session de lecture connues.
        let playback =
            json!({ "itemId": "film", "isDirectPlay": false, "audioStreamIndex": 0, "subtitleStreamIndex": 3 });
        start(&mode, playback, 0.0);
        mode.host.advance(6_000);
        let seek = mode.ask(json!({ "type": "reportSeek", "seconds": 300, "isPaused": false }));
        assert_eq!(seek, json!({ "sent": true, "taken": true }));
        // Le battement d'avant (à 10 s du début) ne tombe plus : il repart du saut.
        mode.host.advance(9_999);
        assert_eq!(mode.sent().len(), 2, "{}", mode.name);
        mode.host.advance(1);
        let sent = mode.sent();
        assert_eq!(
            sent[0].1,
            r#"{"ItemId":"film","MediaSourceId":"film","CanSeek":true,"PlayMethod":"Transcode","AudioStreamIndex":0,"SubtitleStreamIndex":3,"PositionTicks":0,"IsPaused":false}"#
        );
        let progress = r#"{"ItemId":"film","MediaSourceId":"film","PositionTicks":3000000000,"IsPaused":false,"CanSeek":true,"PlayMethod":"Transcode","AudioStreamIndex":0,"SubtitleStreamIndex":3}"#;
        assert_eq!(
            sent[1..],
            [
                ("POST /Sessions/Playing/Progress".to_owned(), progress.to_owned()),
                ("POST /Sessions/Playing/Progress".to_owned(), progress.to_owned()),
            ],
            "{}",
            mode.name
        );
        // Sans session de lecture, aucun encodage à arrêter : l'arrêt seul part.
        mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(mode.sent_lines()[3..], ["POST /Sessions/Playing/Stopped".to_owned()]);
        // Une lecture déjà arrêtée ne se rapporte pas deux fois.
        let again = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(again, json!({ "reported": false, "taken": false }));
        assert_eq!(mode.sent().len(), 4, "{}", mode.name);
    }
}

#[test]
fn edges_only_reports_the_start_and_the_stop_and_nothing_between() {
    for mode in both_modes() {
        mode.accept_reports();
        let mut playback = film();
        playback["edgesOnly"] = json!(true);
        start(&mode, playback, 5.0);
        position(&mode, 40.0, false);
        let seek = mode.ask(json!({ "type": "reportSeek", "seconds": 900, "isPaused": false }));
        assert_eq!(seek, json!({ "sent": false, "taken": false }));
        mode.host.advance(120_000);
        mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(
            mode.sent_lines(),
            [
                "POST /Sessions/Playing".to_owned(),
                kill_line(&mode, "session-1"),
                "POST /Sessions/Playing/Stopped".to_owned(),
            ],
            "{}",
            mode.name
        );
        assert!(mode.sent()[2].1.ends_with(r#""PositionTicks":9000000000}"#));
    }
}

#[test]
fn a_new_title_in_the_middle_of_a_playback_stops_the_previous_one() {
    for mode in both_modes() {
        mode.accept_reports();
        start(&mode, film(), 0.0);
        position(&mode, 1_300.0, false);
        let next = json!({
            "itemId": "episode-2", "isDirectPlay": true, "playSessionId": "session-2",
            "audioStreamIndex": 2, "subtitleStreamIndex": 4,
        });
        let described = mode.ask(json!({ "type": "reportPlayback", "playback": next }));
        assert_eq!(
            described,
            json!({ "previousStop": { "reported": true, "taken": true }, "tracksEdge": null })
        );
        // Porté tel quel : l'arrêt de l'ancien titre porte SA position, mais la
        // session et l'encodage des nouvelles propriétés, et lui-même pour source.
        let sent = mode.sent();
        assert_eq!(sent[1].0, kill_line(&mode, "session-2"), "{}", mode.name);
        assert_eq!(
            sent[2],
            (
                "POST /Sessions/Playing/Stopped".to_owned(),
                r#"{"ItemId":"film","MediaSourceId":"film","PlaySessionId":"session-2","PositionTicks":13000000000}"#
                    .to_owned()
            )
        );
        // L'ancienne lecture est finie : plus de battement tant que la suivante n'a pas commencé.
        mode.host.advance(30_000);
        assert_eq!(mode.sent().len(), 3, "{}", mode.name);
        let started = mode.ask(json!({ "type": "reportStart" }));
        assert_eq!(started["started"], true);
        assert_eq!(
            mode.sent()[3].1,
            r#"{"ItemId":"episode-2","MediaSourceId":"episode-2","PlaySessionId":"session-2","CanSeek":true,"PlayMethod":"DirectPlay","AudioStreamIndex":2,"SubtitleStreamIndex":4,"PositionTicks":0,"IsPaused":false}"#
        );

        // Porté tel quel aussi : le lecteur qui n'a PLUS de titre tient la
        // lecture pour finie sans rapporter d'arrêt — ni là, ni à sa sortie.
        let asked = mode.sent().len();
        let nothing = json!({ "isDirectPlay": true, "audioStreamIndex": 2 });
        let described = mode.ask(json!({ "type": "reportPlayback", "playback": nothing }));
        assert_eq!(described["previousStop"], json!({ "reported": false, "taken": false }));
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": false, "taken": false }));
        mode.host.advance(30_000);
        assert_eq!(mode.sent().len(), asked, "{}", mode.name);
    }
}

#[test]
fn a_track_change_is_an_edge_for_the_channel_and_rides_the_next_heartbeat() {
    for mode in both_modes() {
        mode.accept_reports();
        start(&mode, film(), 30.0);
        mode.host.advance(4_000);
        let mut playback = film();
        playback["subtitleStreamIndex"] = json!(5);
        let described = mode.ask(json!({ "type": "reportPlayback", "playback": playback }));
        assert_eq!(described["previousStop"], Value::Null);
        assert_eq!(described["tracksEdge"]["event"], "tracks");
        assert_eq!(described["tracksEdge"]["state"]["subtitleStreamIndex"], 5);
        // Le battement repart du changement, et porte la nouvelle piste.
        mode.host.advance(9_999);
        assert_eq!(mode.sent().len(), 1, "{}", mode.name);
        mode.host.advance(1);
        assert!(
            mode.sent()[1].1.ends_with(r#""SubtitleStreamIndex":5}"#),
            "{}",
            mode.name
        );
        // La même description redite ne change rien.
        mode.host.advance(5_000);
        let same = mode.ask(json!({ "type": "reportPlayback", "playback": playback }));
        assert_eq!(same, json!({ "previousStop": null, "tracksEdge": null }));
        mode.host.advance(5_000);
        assert_eq!(mode.sent().len(), 3, "{}", mode.name);
        mode.ask(json!({ "type": "reportStop" }));
    }
}

#[test]
fn a_failed_report_breaks_nothing_and_nothing_starts_twice() {
    for mode in both_modes() {
        // Jellyfin ne répond à rien : le geste répond quand même.
        let started = start(&mode, film(), 0.0);
        assert_eq!(started["started"], true);
        assert_eq!(started["taken"], false, "{}", mode.name);
        // Une écriture se rejoue une fois (l'échelle du socle), pas plus.
        assert_eq!(mode.sent_lines(), ["POST /Sessions/Playing"; 2]);
        let again = mode.ask(json!({ "type": "reportStart", "initialPositionSeconds": 50 }));
        assert_eq!(again, json!({ "started": false, "taken": false, "described": null }));
        // Le battement continue, et reprend dès que Jellyfin revient.
        mode.answer(HttpMethod::Post, "/Sessions/Playing/Progress", 204, "");
        mode.answer(HttpMethod::Delete, "/Videos/ActiveEncodings", 204, "");
        mode.host.advance(10_000);
        assert_eq!(mode.sent_lines()[2..], ["POST /Sessions/Playing/Progress".to_owned()]);
        // Un serveur qui refuse l'arrêt : dit, sans refus de la porte.
        mode.answer(HttpMethod::Post, "/Sessions/Playing/Stopped", 500, "{}");
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": true, "taken": false }), "{}", mode.name);
        // Sans file demandée, rien n'est gardé sur l'appareil.
        assert_eq!(mode.host.platform.item("tentacle_playback_outbox"), None);
    }
}

#[test]
fn without_a_title_or_a_session_nothing_leaves() {
    for mode in both_modes() {
        mode.accept_reports();
        let playback = json!({ "isDirectPlay": true, "audioStreamIndex": 0, "playSessionId": "session-9" });
        let started = mode.ask(json!({ "type": "reportStart", "playback": playback }));
        assert_eq!(started["started"], false);
        // Sortir avant la première image : l'encodage est arrêté, aucun arrêt rapporté.
        let stopped = mode.ask(json!({ "type": "reportStop" }));
        assert_eq!(stopped, json!({ "reported": false, "taken": false }));
        assert_eq!(mode.sent_lines(), [kill_line(&mode, "session-9")], "{}", mode.name);
        let killed = mode.ask(json!({ "type": "killTranscode", "playSessionId": "session a/b" }));
        assert_eq!(killed, true);
        assert!(mode.sent_lines()[1].ends_with("&playSessionId=session%20a%2Fb"));
    }
    // Sans session ouverte : le geste répond, rien ne part.
    let host = crate::host::testing::TestHost::new();
    let reply = host.ask(json!({ "domain": "playback", "type": "reportStart", "playback": film() }));
    assert_eq!(reply["data"]["started"], true, "{reply}");
    assert_eq!(reply["data"]["taken"], false);
    assert!(host.http.requests().is_empty());
    let stopped = host.ask(json!({ "domain": "playback", "type": "reportStop" }));
    assert_eq!(stopped["data"], json!({ "reported": true, "taken": false }));
    assert_eq!(host.alive_tasks(), 0);
}
