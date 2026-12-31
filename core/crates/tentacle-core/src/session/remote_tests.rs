//! La télécommande de l'appareil : les règles (commande → geste, message borné), puis les deux
//! chemins de bout en bout — le canal du serveur Tentacle et la socket de Jellyfin en direct — sur
//! des sockets de doublure. Avant le 06/12, aucun des deux ne disait rien : un « Pause » ou un
//! « Message » du tableau de bord n'atteignait jamais le bureau.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::*;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

#[test]
fn chaque_commande_de_lecture_a_son_geste() {
    assert_eq!(playstate_gesture("Stop", None), Some(RemoteGesture::Stop));
    assert_eq!(playstate_gesture("Pause", None), Some(RemoteGesture::Pause));
    assert_eq!(playstate_gesture("Unpause", None), Some(RemoteGesture::Play));
    assert_eq!(playstate_gesture("PlayPause", None), Some(RemoteGesture::TogglePause));
    assert_eq!(playstate_gesture("NextTrack", None), Some(RemoteGesture::Next));
    assert_eq!(playstate_gesture("PreviousTrack", None), Some(RemoteGesture::Previous));
    assert_eq!(
        playstate_gesture("Seek", Some(905_000_000.0)),
        Some(RemoteGesture::SeekTo { seconds: 90.5 })
    );
    // `Rewind` recule de 10 s, `FastForward` avance de 30 s — partout pareil (`useSessionRemote.ts`).
    assert_eq!(
        playstate_gesture("Rewind", None),
        Some(RemoteGesture::SeekBy { seconds: -10.0 })
    );
    assert_eq!(
        playstate_gesture("FastForward", None),
        Some(RemoteGesture::SeekBy { seconds: 30.0 })
    );
    // Un saut sans position, une commande inconnue : rien.
    assert_eq!(playstate_gesture("Seek", None), None);
    assert_eq!(playstate_gesture("Explode", None), None);
}

#[test]
fn seules_les_pistes_concernent_le_lecteur() {
    let index = |value: Value| json!({ "Index": value });
    assert_eq!(
        general_gesture("SetAudioStreamIndex", &index(json!("2"))),
        Some(RemoteGesture::AudioTrack { index: 2 })
    );
    assert_eq!(
        general_gesture("SetSubtitleStreamIndex", &index(json!("5"))),
        Some(RemoteGesture::SubtitleTrack { index: Some(5) })
    );
    // Jellyfin coupe les sous-titres par -1.
    assert_eq!(
        general_gesture("SetSubtitleStreamIndex", &index(json!(-1))),
        Some(RemoteGesture::SubtitleTrack { index: None })
    );
    assert_eq!(general_gesture("SetAudioStreamIndex", &index(json!("1.5"))), None);
    assert_eq!(general_gesture("SetAudioStreamIndex", &json!({})), None);
    assert_eq!(general_gesture("SetVolume", &json!({ "Volume": "40" })), None);
}

#[test]
fn le_message_est_borne_comme_sur_le_web() {
    // Le titre que Jellyfin impose à un message sans titre s'efface.
    let plain = admin_message(" Message from Server ", "Pause dans 5 min", None);
    assert_eq!(plain.header, "");
    assert_eq!(plain.duration_ms, None, "sans délai : jusqu'à ce qu'on le ferme");
    // Le délai tenu à l'écran : 3 à 60 s.
    assert_eq!(admin_message("", "x", Some(1_000.0)).duration_ms, Some(3_000));
    assert_eq!(admin_message("", "x", Some(10_000.0)).duration_ms, Some(10_000));
    assert_eq!(admin_message("", "x", Some(900_000.0)).duration_ms, Some(60_000));
    assert_eq!(admin_message("", "x", Some(0.0)).duration_ms, None);
    // Les longueurs du serveur (`generalMessage.ts`).
    let long = admin_message(&"h".repeat(300), &"é".repeat(3_000), None);
    assert_eq!(long.header.chars().count(), 200);
    assert_eq!(long.text.chars().count(), 2_000);
}

#[test]
fn l_evenement_se_lit_tel_quel_chez_les_clients() {
    let gesture = SessionEvent::Remote {
        gesture: RemoteGesture::SeekBy { seconds: -10.0 },
    };
    assert_eq!(
        serde_json::to_value(&gesture).unwrap(),
        json!({ "type": "remote", "gesture": { "kind": "seekBy", "seconds": -10.0 } })
    );
    let message = admin_message("Info", "Coupure à 23 h", Some(30_000.0));
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({ "header": "Info", "text": "Coupure à 23 h", "durationMs": 30_000 })
    );
}

/// Un message seul à l'écran, tel que la pile le dit.
fn alone(text: &str, duration_ms: u32) -> Value {
    let message = json!({ "id": 1, "header": "", "text": text, "durationMs": duration_ms, "remainingMs": duration_ms, "running": true });
    json!({ "type": "adminMessages", "messages": [message] })
}

/// Les évènements `session` que le cœur dit, dans l'ordre.
fn listen(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe(move |event| {
        let mut event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "session" && matches!(event["type"].as_str(), Some("remote" | "adminMessages")) {
            event.as_object_mut().unwrap().remove("domain");
            sink.borrow_mut().push(event);
        }
    });
    heard
}

fn live_start(host: &TestHost) {
    let status = host.ask(json!({ "domain": "library", "type": "liveStart" }));
    assert_eq!(status["data"]["running"], true, "{status}");
    host.settle();
}

#[test]
fn le_canal_du_serveur_tentacle_atteint_l_appareil() {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    let heard = listen(&host);
    live_start(&host);
    let server = host.sockets.last().unwrap();
    server.server_sends(r#"{"type":"session:command","command":"Pause"}"#);
    server.server_sends(r#"{"type":"session:command","command":"Seek","seekPositionTicks":600000000}"#);
    server.server_sends(r#"{"type":"session:general","name":"SetAudioStreamIndex","arguments":{"Index":"3"}}"#);
    server.server_sends(r#"{"type":"session:message","header":"","text":"On coupe dans 5 min","timeoutMs":10000}"#);
    host.settle();
    assert_eq!(
        *heard.borrow(),
        [
            json!({ "type": "remote", "gesture": { "kind": "pause" } }),
            json!({ "type": "remote", "gesture": { "kind": "seekTo", "seconds": 60.0 } }),
            json!({ "type": "remote", "gesture": { "kind": "audioTrack", "index": 3 } }),
            alone("On coupe dans 5 min", 10_000),
        ]
    );
}

#[test]
fn en_direct_la_socket_de_jellyfin_atteint_l_appareil() {
    let host = TestHost::with_direct_session();
    host.http.json(
        HttpMethod::Get,
        "/System/Info/Public",
        200,
        r#"{"Id":"abc","Version":"10.11.11"}"#,
    );
    host.http.json(HttpMethod::Get, "/System/Info", 403, "{}");
    let heard = listen(&host);
    live_start(&host);
    // La socket ouverte, l'appareil se dit pilotable — sans quoi Jellyfin le tient pour « non pilotable ».
    let declared: Vec<_> = host
        .http
        .requests()
        .into_iter()
        .filter(|request| request.method == HttpMethod::Post && request.url.ends_with("/Sessions/Capabilities/Full"))
        .collect();
    assert_eq!(declared.len(), 1);
    let body: Value = serde_json::from_slice(declared[0].body.as_deref().unwrap_or_default()).unwrap();
    assert_eq!(body["SupportsMediaControl"], true);
    assert_eq!(
        body["SupportedCommands"],
        json!(["DisplayMessage", "SetAudioStreamIndex", "SetSubtitleStreamIndex"])
    );
    let socket = host.sockets.last().unwrap();
    let say = |kind: &str, data: Value| json!({ "MessageType": kind, "Data": data }).to_string();
    socket.server_sends(&say(
        "Playstate",
        json!({ "Command": "Stop", "ControllingUserId": "admin" }),
    ));
    socket.server_sends(&say(
        "GeneralCommand",
        json!({ "Name": "DisplayMessage", "Arguments": { "Header": "Message from Server", "Text": "Bonsoir", "TimeoutMs": "5000" } }),
    ));
    socket.server_sends(&say(
        "GeneralCommand",
        json!({ "Name": "SetSubtitleStreamIndex", "Arguments": { "Index": "-1" } }),
    ));
    host.settle();
    assert_eq!(
        *heard.borrow(),
        [
            json!({ "type": "remote", "gesture": { "kind": "stop" } }),
            alone("Bonsoir", 5_000),
            json!({ "type": "remote", "gesture": { "kind": "subtitleTrack", "index": null } }),
        ]
    );
}
