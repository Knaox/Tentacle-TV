//! Le lien avec la coquille de lecture : la règle sur l'état seul, puis la
//! porte sur un faux serveur Tentacle (faits, effets, refus d'un autre membre).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::{WtGroupSkip, WtPlaybackFacts, compute, fill_overlay_facts};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};
use crate::playback::overlay::PlaybackOverlayFacts;
use crate::playback::segments::SegmentType;
use crate::watch_together::model::WtRoomState;

const NOW: f64 = 1_794_000_000_000.0;

/// Une salle sur `film`, à 100 s, « tous prêts » ; `over` : ce qui change.
fn room_json(over: Value) -> Value {
    let mut room = json!({ "groupId": "g1", "hostUserId": "hote", "epoch": 4, "itemId": "film", "paused": false,
        "positionTicks": 1_000_000_000.0, "stateAtServerTime": NOW, "pauseReason": null, "allReady": true,
        "members": [{ "userId": "moi", "username": "Moi" }, { "userId": "hote", "username": "Hôte" }] });
    for (key, value) in over.as_object().cloned().unwrap_or_default() {
        room[key] = value;
    }
    room
}

fn room(over: Value) -> WtRoomState {
    serde_json::from_value(room_json(over)).expect("une salle lisible")
}

fn pending(skip_at_seconds: f64, segment_type: &str) -> Value {
    json!({ "pendingSkip": { "segmentType": segment_type, "segmentStartTicks": 900_000_000.0,
        "toTicks": 1_500_000_000.0, "skipAtPositionTicks": skip_at_seconds * 10_000_000.0, "byUserId": "hote" } })
}

#[test]
fn without_a_room_the_player_is_alone() {
    assert_eq!(compute(None, Some("film"), Some(3.0), NOW), WtPlaybackFacts::default());
    // Une salle sans titre demandé par le lecteur : pas de séance pour lui.
    let idle = room(json!({}));
    assert!(!compute(Some(&idle), None, None, NOW).group_session);
}

#[test]
fn a_ready_room_on_this_title_holds_nothing() {
    let ready = room(json!({}));
    let facts = compute(Some(&ready), Some("film"), Some(100.4), NOW);
    assert_eq!(
        facts,
        WtPlaybackFacts {
            group_session: true,
            on_group_item: true,
            group_skip: None,
            group_skip_held: false,
            proposes_skip: true,
            // La salle joue : le lecteur qui la rejoint s'ouvre où elle en est, en lecture.
            join_start_seconds: facts.join_start_seconds,
            join_paused: false,
        }
    );
    assert!(
        facts
            .join_start_seconds
            .is_some_and(|start| (start - 100.4).abs() < 1.0)
    );
    // Sur un AUTRE titre que celui de la salle : aucune position de groupe (la reprise du membre vaut).
    assert_eq!(compute(Some(&ready), Some("autre"), None, NOW).join_start_seconds, None);
    // La salle est en pause à 42 s : il s'y ouvre, en pause.
    let paused = room(json!({ "paused": true, "positionTicks": 420_000_000.0 }));
    let joining = compute(Some(&paused), Some("film"), None, NOW);
    assert_eq!((joining.join_start_seconds, joining.join_paused), (Some(42.0), true));
}

#[test]
fn skips_are_held_until_everyone_is_ready_and_here() {
    // La salle attend un membre.
    let waiting = room(json!({ "allReady": false, "paused": true, "waitingForUserIds": ["hote"] }));
    assert!(compute(Some(&waiting), Some("film"), Some(100.0), NOW).group_skip_held);
    // Quelqu'un arrive : jamais « tous prêts », même si le serveur le dit.
    let arriving = room(json!({ "arrivingUserIds": ["u3"] }));
    assert!(compute(Some(&arriving), Some("film"), Some(100.0), NOW).group_skip_held);
    // Ce lecteur n'est pas là où est la salle (un arrivant pas encore posé).
    let ready = room(json!({}));
    assert!(compute(Some(&ready), Some("film"), Some(40.0), NOW).group_skip_held);
    // La salle est sur un AUTRE titre : séance active, sauts retenus, rien d'armé.
    let facts = compute(Some(&ready), Some("autre"), Some(100.0), NOW);
    assert!(facts.group_session && !facts.on_group_item && facts.group_skip_held);
}

#[test]
fn the_room_countdown_follows_the_room_position() {
    let armed = room(pending(105.0, "Intro"));
    let skip = |server_now: f64| compute(Some(&armed), Some("film"), None, server_now).group_skip;
    let intro = |countdown_seconds: f64| {
        Some(WtGroupSkip {
            segment_type: SegmentType::Intro,
            countdown_seconds,
        })
    };
    assert_eq!(skip(NOW), intro(5.0));
    assert_eq!(skip(NOW + 2_300.0), intro(3.0));
    // Jamais sous 1 : le saut part au serveur, pas ici.
    assert_eq!(skip(NOW + 9_000.0), intro(1.0));
    // En pause, le chiffre est figé.
    let frozen = room({
        let mut over = pending(105.0, "Outro");
        over["paused"] = json!(true);
        over
    });
    let facts = compute(Some(&frozen), Some("film"), None, NOW + 60_000.0);
    assert_eq!(facts.group_skip.map(|skip| skip.countdown_seconds), Some(5.0));
    // Un type que ce cœur ne connaît pas : aucun décompte, sans erreur.
    let unknown = room(pending(105.0, "Bonus"));
    assert_eq!(compute(Some(&unknown), Some("film"), None, NOW).group_skip, None);
    // Sur un autre titre, le décompte de la salle ne regarde pas ce lecteur.
    assert_eq!(compute(Some(&armed), Some("autre"), None, NOW).group_skip, None);
}

/// Un faux serveur Tentacle ; `events` : ce que le domaine dit de lui-même.
fn bench() -> (TestHost, Rc<RefCell<Vec<Value>>>) {
    let host = TestHost::with_server_session();
    host.sockets.serve(|text| {
        let message: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if message["type"] == "auth" {
            vec![r#"{"type":"auth_ok"}"#.to_owned()]
        } else {
            Vec::new()
        }
    });
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body = match (request.method, path.as_str()) {
            (HttpMethod::Get, "/api/watch-together/group") => Value::Null,
            (HttpMethod::Get, "/api/watch-together/invites") => json!([]),
            (HttpMethod::Post, "/api/watch-together/group") => {
                room_json(json!({ "members": [{ "userId": TEST_USER_ID, "username": "Moi" }] }))
            }
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["domain"] == "watchTogether" {
            sink.borrow_mut().push(event);
        }
    });
    (host, events)
}

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("watchTogether"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

/// Les messages `wt:*` que le cœur a écrits au canal du serveur.
fn written(host: &TestHost, kind: &str) -> Vec<Value> {
    let socket = host.sockets.last().expect("le canal du serveur");
    socket
        .sent_texts()
        .iter()
        .filter_map(|text| serde_json::from_str::<Value>(text).ok())
        .filter(|message| message["type"] == kind)
        .collect()
}

#[test]
fn the_player_reads_the_session_and_talks_to_the_room_by_the_door() {
    let (host, events) = bench();
    // Hors séance : rien, et aucun effet ne part.
    let alone = ask(&host, "playbackFacts", json!({ "itemId": "film" }));
    assert_eq!(alone["data"]["groupSession"], false, "{alone}");
    let effect = json!({ "itemId": "film", "effect": { "kind": "nextDismissNotify" } });
    assert_eq!(ask(&host, "overlayEffect", effect.clone())["data"], false);

    assert_eq!(ask(&host, "sessionOpen", json!({}))["status"], "ok");
    assert_eq!(ask(&host, "sessionCreate", json!({ "itemId": "film" }))["status"], "ok");
    host.settle();
    let facts = ask(&host, "playbackFacts", json!({ "itemId": "film" }));
    assert_eq!(facts["data"]["groupSession"], true, "{facts}");
    assert_eq!(facts["data"]["groupSkipHeld"], false);
    assert_eq!(facts["data"]["groupSkip"], Value::Null);

    // Le serveur arme un décompte : la salle le dit, le lecteur le lit.
    let now = host.context().now_ms() as f64;
    let mut armed = room_json(pending(103.0, "Intro"));
    armed["epoch"] = json!(5);
    armed["stateAtServerTime"] = json!(now);
    armed["members"] = json!([{ "userId": TEST_USER_ID, "username": "Moi" }]);
    let socket = host.sockets.last().expect("le canal du serveur");
    socket.server_sends(
        &json!({ "type": "wt:state", "state": armed, "cause": "skip", "originUserId": null }).to_string(),
    );
    host.settle();
    let facts = ask(
        &host,
        "playbackFacts",
        json!({ "itemId": "film", "positionSeconds": 100.2 }),
    );
    assert_eq!(facts["data"]["groupSkip"]["segmentType"], "Intro", "{facts}");
    assert_eq!(facts["data"]["groupSkip"]["countdownSeconds"], 3.0);

    // Les effets de la coquille partent sur le canal, dans les mots du contrat.
    let propose = json!({ "itemId": "film", "effect": { "kind": "skipPropose", "segmentType": "Intro",
        "isEpisode": true, "segmentStartMs": 90_000.4, "toMs": 150_000 } });
    assert_eq!(ask(&host, "overlayEffect", propose.clone())["data"], true);
    let sent = written(&host, "wt:skipPropose");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["segmentStartTicks"], 900_004_000.0, "{}", sent[0]);
    assert_eq!(
        (&sent[0]["toTicks"], &sent[0]["isEpisode"]),
        (&json!(1_500_000_000.0), &json!(true))
    );
    // Sur un autre titre que celui de la salle, une proposition ne part pas.
    let elsewhere = json!({ "itemId": "autre", "effect": propose["effect"] });
    assert_eq!(ask(&host, "overlayEffect", elsewhere)["data"], false);
    let dismiss = json!({ "itemId": "film", "effect": { "kind": "segmentDismissNotify", "segmentType": "Outro" } });
    assert_eq!(ask(&host, "overlayEffect", dismiss)["data"], true);
    assert_eq!(written(&host, "wt:skipIntroDismiss")[0]["segmentType"], "Outro");
    assert_eq!(ask(&host, "overlayEffect", effect)["data"], true);
    assert_eq!(written(&host, "wt:autonextDismiss").len(), 1);

    // Le refus d'un autre membre arrive en évènement ; sans type : l'intro.
    for message in [
        json!({ "type": "wt:skipIntroDismiss", "originUserId": "hote", "segmentType": "Recap" }),
        json!({ "type": "wt:skipIntroDismiss", "originUserId": "hote" }),
        json!({ "type": "wt:autonextDismiss", "originUserId": "hote" }),
    ] {
        socket.server_sends(&message.to_string());
    }
    host.settle();
    let dismissals: Vec<Value> = events
        .borrow()
        .iter()
        .filter(|event| event["type"] == "remoteDismiss")
        .map(|event| event["dismissal"].clone())
        .collect();
    assert_eq!(
        dismissals,
        vec![
            json!({ "kind": "segment", "segmentType": "Recap" }),
            json!({ "kind": "segment", "segmentType": "Intro" }),
            json!({ "kind": "next" }),
        ]
    );
}

fn overlay_facts(over: Value) -> PlaybackOverlayFacts {
    let mut facts = json!({ "itemId": "film", "isEpisode": true, "hasNextEpisode": true, "positionSeconds": 100.0,
        "durationSeconds": 1_400.0, "hasStarted": true, "playbackEnded": false, "segments": [], "settings": {} });
    for (key, value) in over.as_object().cloned().unwrap_or_default() {
        facts[key] = value;
    }
    serde_json::from_value(facts).expect("des faits lisibles")
}

#[test]
fn the_core_fills_the_overlay_facts_only_when_the_player_said_nothing() {
    let (host, _) = bench();
    let context = host.context();
    // Hors séance : les faits restent ceux du lecteur.
    let mut facts = overlay_facts(json!({}));
    assert!(!fill_overlay_facts(&context, &mut facts));
    assert_eq!(facts.group_session, None);

    ask(&host, "sessionOpen", json!({}));
    ask(&host, "sessionCreate", json!({ "itemId": "film" }));
    host.settle();
    // Loin de la salle (elle est à 100 s) : séance posée, sauts retenus.
    let mut facts = overlay_facts(json!({ "positionSeconds": 12.0 }));
    assert!(fill_overlay_facts(&context, &mut facts));
    assert_eq!(
        (facts.group_session, facts.group_skip_held, facts.proposes_skip),
        (Some(true), Some(true), true)
    );
    // Un client qui tient sa propre séance a déjà parlé : rien n'est retouché.
    let mut facts = overlay_facts(json!({ "groupSession": false }));
    assert!(!fill_overlay_facts(&context, &mut facts));
    assert_eq!((facts.group_session, facts.group_skip_held), (Some(false), None));
}
