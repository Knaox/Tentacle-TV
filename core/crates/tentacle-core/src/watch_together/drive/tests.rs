//! Le siège, éprouvé PAR LA PORTE sur l'hôte de doublures : le moteur tenu
//! par le cœur, réveillé par la minuterie du socle, pilotant un lecteur qu'il
//! ne voit qu'en instantanés.

use serde_json::{Value, json};

use super::bench::{Bench, commands, sent};

/// Le siège installé dans une salle en pause à 600 s, lecteur posé et prêt.
fn settled_in_a_paused_room() -> Bench {
    let bench = Bench::seated();
    bench.ask("playerSnapshot", json!({ "snapshot": bench.snapshot(600.0, true) }));
    let reply = bench.render(bench.room(1, true, 600.0, bench.now()));
    assert_eq!(reply["data"], json!({ "active": true, "onGroupItem": true }), "{reply}");
    bench
}

#[test]
fn mounted_the_engine_joins_the_session_and_measures_its_clock() {
    let bench = settled_in_a_paused_room();
    let events = bench.drain();
    assert_eq!(events[0].1["type"], "clockSampling");
    assert_eq!(events[0].1["periodMs"], 5000.0);
    let messages = sent(&events);
    assert_eq!(
        messages[0],
        json!({ "type": "wt:presence", "inPlayback": true, "itemId": "film", "protocolVersion": 2.0, "rttMs": 20.0 })
    );
    assert_eq!(
        messages[1],
        json!({ "type": "wt:buffering", "buffering": false, "rttMs": 20.0 })
    );
    // La rafale d'horloge de l'entrée en séance : tenue par la minuterie du cœur, sans que le client rappelle.
    bench.host.advance(450);
    let bursts: Vec<u64> = bench
        .drain()
        .iter()
        .filter(|(_, event)| event["type"] == "clockSampleNow")
        .map(|(at, _)| *at)
        .collect();
    assert_eq!(bursts, [200, 400]);
    assert_eq!(bench.host.alive_tasks(), 1, "un seul réveil en attente");
}

#[test]
fn a_scheduled_resume_starts_the_player_at_the_agreed_time_then_drift_is_corrected() {
    let bench = settled_in_a_paused_room();
    bench.host.advance(500);
    bench.drain();
    // Le serveur planifie la reprise dans 500 ms.
    let resume_at = bench.now() + 500.0;
    bench.render(bench.room(2, false, 600.0, resume_at));
    bench.host.advance(450);
    assert!(commands(&bench.drain()).is_empty(), "rien avant l'heure");
    bench.host.advance(100);
    let started = commands(&bench.drain());
    assert_eq!(
        started,
        [(1_000, json!({ "kind": "play" }))],
        "l'ordre part À l'heure convenue"
    );
    // Le lecteur part 120 ms plus tard : le moteur le rattrape à la vitesse, par petits pas.
    bench.host.advance(70);
    bench.ask(
        "playerPlayState",
        json!({ "paused": false, "echo": true, "snapshot": bench.snapshot(600.0, false) }),
    );
    bench.host.advance(400);
    let rates: Vec<f64> = commands(&bench.drain())
        .iter()
        .filter(|(_, command)| command["kind"] == "setRate")
        .filter_map(|(_, command)| command["rate"].as_f64())
        .collect();
    // 120 ms de retard, lus dans l'instantané joint à l'évènement (sans lui, le lecteur semblerait
    // arrêté et la vitesse irait au plafond) : 1 + 0,12 / 3, au pas de 0,005.
    assert_eq!(rates, [1.04, 1.035]);
    // Rattrapé (le client dit où en est son lecteur) : la vitesse revient à 1.
    let aligned = 600.0 + (bench.now() - resume_at) / 1000.0;
    bench.ask("playerSnapshot", json!({ "snapshot": bench.snapshot(aligned, false) }));
    bench.host.advance(400);
    let back: Vec<Value> = commands(&bench.drain())
        .into_iter()
        .map(|(_, command)| command)
        .collect();
    assert_eq!(
        back.last(),
        Some(&json!({ "kind": "setRate", "rate": 1.0 })),
        "{back:?}"
    );
}

#[test]
fn a_remote_pause_and_a_local_request_go_through_the_door() {
    let bench = settled_in_a_paused_room();
    bench.host.advance(500);
    bench.drain();
    // L'utilisateur demande la lecture : le moteur s'en charge, le client ne joue pas lui-même.
    let reply = bench.ask("requestPlay", json!({ "snapshot": bench.snapshot(600.0, true) }));
    assert_eq!(reply["data"], true, "{reply}");
    let asked = sent(&bench.drain());
    assert_eq!(
        asked.first().map(|message| message["type"].clone()),
        Some(json!("wt:play")),
        "{asked:?}"
    );
    // La salle joue, puis quelqu'un met en pause à 612 s : le lecteur reçoit l'ordre.
    let resume_at = bench.now() + 300.0;
    bench.render(bench.room(2, false, 600.0, resume_at));
    bench.host.advance(320);
    bench.ask(
        "playerPlayState",
        json!({ "paused": false, "echo": true, "snapshot": bench.snapshot(600.0, false) }),
    );
    bench.host.advance(1_000);
    bench.drain();
    bench.render(bench.room(3, true, 612.0, bench.now()));
    let orders: Vec<Value> = commands(&bench.drain())
        .into_iter()
        .map(|(_, command)| command)
        .collect();
    assert!(orders.contains(&json!({ "kind": "pause" })), "{orders:?}");
    assert!(
        orders.contains(&json!({ "kind": "seekTo", "seconds": 612.0 })),
        "{orders:?}"
    );
}

#[test]
fn nothing_is_sent_on_a_closed_channel_and_no_order_goes_to_an_unmounted_player() {
    let bench = Bench::new();
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    // Canal fermé, lecteur pas monté : le moteur entre en séance sans rien dire à personne.
    bench.render(bench.room(1, false, 600.0, bench.now() + 300.0));
    bench.host.advance(1_500);
    let quiet = bench.drain();
    assert!(sent(&quiet).is_empty(), "{quiet:?}");
    assert!(commands(&quiet).is_empty(), "{quiet:?}");
    // Le canal s'ouvre : le moteur se présente — et n'ordonne toujours rien à un lecteur qui n'est pas là.
    bench.ask("channelStatus", json!({ "open": true }));
    let now = bench.now();
    bench.ask(
        "clockSample",
        json!({ "sentAt": now - 20.0, "serverTime": now - 10.0, "receivedAt": now }),
    );
    bench.render(bench.room(2, false, 600.0, bench.now() + 300.0));
    bench.host.advance(1_500);
    let waiting = bench.drain();
    assert!(commands(&waiting).is_empty(), "{waiting:?}");
    let hello = sent(&waiting);
    assert!(
        hello.iter().any(|message| message["type"] == "wt:presence"),
        "{hello:?}"
    );
    // Le lecteur se monte, en pause à 0 dans une salle qui joue : il reçoit ses ordres.
    bench.ask("playerMounted", json!({ "mounted": true }));
    bench.ask(
        "playerBuffering",
        json!({ "buffering": false, "snapshot": bench.snapshot(0.0, true) }),
    );
    bench.host.advance(1_000);
    assert!(!commands(&bench.drain()).is_empty(), "le lecteur monté ne reçoit rien");
}

#[test]
fn a_player_that_unmounts_stops_receiving_orders() {
    let bench = settled_in_a_paused_room();
    bench.host.advance(500);
    let resume_at = bench.now() + 300.0;
    bench.render(bench.room(2, false, 600.0, resume_at));
    bench.host.advance(320);
    // Le lecteur joue, 100 ms derrière la salle : le moteur le corrige…
    let behind = |bench: &Bench| 600.0 + (bench.now() - resume_at) / 1000.0 - 0.1;
    bench.ask(
        "playerPlayState",
        json!({ "paused": false, "echo": true, "snapshot": bench.snapshot(behind(&bench), false) }),
    );
    bench.host.advance(450);
    assert!(!commands(&bench.drain()).is_empty(), "un lecteur en retard est corrigé");
    // … puis il se démonte (on quitte l'écran de lecture) : plus un ordre, même s'il « traîne » toujours.
    bench.ask("playerMounted", json!({ "mounted": false }));
    bench.host.advance(2_000);
    let after = commands(&bench.drain());
    assert!(after.is_empty(), "{after:?}");
}

#[test]
fn without_an_engine_the_door_refuses_and_unmounting_silences_everything() {
    let bare = Bench::new();
    for (kind, fields) in [
        (
            "engineRender",
            json!({ "props": { "room": null, "isInGroup": false, "selfId": null, "itemId": null, "claimStartSeconds": null } }),
        ),
        ("playerMounted", json!({ "mounted": true })),
        ("requestPlay", json!({})),
        ("channelStatus", json!({ "open": true })),
        ("playerFatalError", json!({})),
    ] {
        let reply = bare.ask(kind, fields);
        assert_eq!(reply["code"], "wt_no_engine", "{kind} : {reply}");
    }
    // Hors séance, le moteur n'a rien à attendre : aucun réveil.
    bare.ask("engineMount", json!({ "device": "appareil-a" }));
    let idle = bare.ask("engineRender", json!({ "props": { "room": null, "isInGroup": false, "selfId": "moi", "itemId": "film", "claimStartSeconds": null } }));
    assert_eq!(idle["data"], json!({ "active": false, "onGroupItem": false }), "{idle}");
    assert_eq!(bare.host.alive_tasks(), 0);

    let bench = settled_in_a_paused_room();
    bench.drain();
    assert_eq!(bench.ask("engineUnmount", json!({}))["status"], "ok");
    // Le moteur quitte la lecture de la séance en partant, puis plus rien : ni réveil, ni évènement.
    let leaving = sent(&bench.drain());
    assert!(
        leaving
            .iter()
            .any(|message| message["type"] == "wt:presence" && message["inPlayback"] == false),
        "{leaving:?}"
    );
    assert_eq!(bench.host.alive_tasks(), 0);
    bench.host.advance(10_000);
    assert!(bench.drain().is_empty());
}
