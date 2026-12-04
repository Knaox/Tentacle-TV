//! LANCER un titre pour son groupe, en direct (K-11, vague 4K) : l'appareil qui lance a son lecteur
//! ouvert AVANT que le groupe ait le titre — il le revendique (`SetNewQueue`), Jellyfin met le groupe
//! en attente et attend le « prêt » de CHACUN, le sien compris. Relevé du banc à deux apps du 04/12
//! (binaires du 01/12 et de `dev`) : le lanceur ne disait jamais `/SyncPlay/Ready`, le groupe restait
//! `Waiting` pour toujours — ni départ commun, ni pause, ni saut relayés. La CAUSE : l'appareil tient
//! DEUX sockets chez Jellyfin (la veille de la bibliothèque et le canal de la séance) et Jellyfin ne
//! remet chaque message qu'à UNE (la plus récemment active) — la file du groupe tombait sur celle de
//! la bibliothèque, qui l'ignorait.

use serde_json::{Value, json};

use super::tests::{Bench, ITEM, PLAYLIST_ITEM};
use crate::host::testing::TestHost;

/// Où le lanceur en était de ce titre (sa reprise) : la position revendiquée pour le groupe.
const RESUME_S: f64 = 21.708;
const RESUME_TICKS: f64 = 217_080_000.0;

fn snapshot(bench: &Bench, position: f64, paused: bool, ready: bool) -> Value {
    json!({ "positionSeconds": position, "paused": paused, "mediaReady": ready, "seeking": false,
        "buffering": false, "rate": 1.0, "atMs": bench.host.now_ms() })
}

/// Dans un groupe SANS titre, le lecteur de l'appareil ouvert sur `ITEM` : il le lance pour le groupe.
fn launching() -> Bench {
    let bench = Bench::new(TestHost::with_direct_session());
    // La veille de la bibliothèque tourne, comme dans l'app : sa socket s'ouvre la première.
    let live = bench.host.ask(json!({ "domain": "library", "type": "liveStart" }));
    assert_eq!(live["status"], "ok", "{live}");
    bench.host.settle();
    let reply = bench.ask("syncplayCreate", json!({ "groupName": "Salon" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    bench.update(
        "GroupJoined",
        json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Idle",
        "Participants": ["Knaoxtest"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
    );
    bench.host.advance(1_500);
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    // Le titre n'est pas encore chargé : la reprise du lanceur n'est pas connue, rien ne part.
    let props = |claim: Value| json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": ITEM, "claimStartSeconds": claim });
    bench.ask("engineRender", json!({ "props": props(Value::Null) }));
    bench.host.settle();
    assert!(!bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()));
    // Le titre est chargé : il est revendiqué pour le groupe, à la reprise du lanceur.
    bench.ask("engineRender", json!({ "props": props(json!(RESUME_S)) }));
    bench.host.settle();
    bench
}

/// Jellyfin répond au lancement : la file, puis le groupe en attente des « prêts » — remis à la
/// socket de la BIBLIOTHÈQUE (la première ouverte), comme au banc.
fn queue_arrives(bench: &Bench) {
    let library = bench.host.sockets.opened()[0].clone();
    let tell = |kind: &str, data: Value| {
        let message = json!({ "MessageType": "SyncPlayGroupUpdate", "MessageId": "m",
            "Data": { "GroupId": "g1", "Type": kind, "Data": data } });
        library.server_sends(&message.to_string());
        bench.host.settle();
    };
    tell(
        "PlayQueue",
        json!({ "Reason": "NewPlaylist", "LastUpdate": "2026-11-13T00:51:27.9Z",
        "Playlist": [{ "ItemId": ITEM, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
        "StartPositionTicks": RESUME_TICKS, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }),
    );
    tell("StateUpdate", json!({ "State": "Waiting", "Reason": "Buffer" }));
}

fn readies(bench: &Bench) -> Vec<Value> {
    let calls = bench.calls.borrow();
    let ready = calls.iter().filter(|(path, _)| path == "/SyncPlay/Ready");
    ready.map(|(_, body)| body.clone()).collect()
}

fn orders(bench: &Bench) -> Vec<Value> {
    let events = bench.drain();
    let commands = events.iter().filter(|(_, event)| event["type"] == "playerCommand");
    commands.map(|(_, event)| event["command"]["kind"].clone()).collect()
}

#[test]
fn the_launcher_claims_the_title_then_says_ready_once_its_player_has_loaded() {
    let bench = launching();
    let paths = bench.paths();
    assert!(paths.contains(&"/SyncPlay/SetNewQueue".to_owned()), "{paths:?}");
    queue_arrives(&bench);
    bench.drain();
    // Le lecteur du lanceur s'est ouvert EN LECTURE (rien ne lui disait d'attendre) : chargé, il joue.
    bench.host.advance(1_300);
    bench.ask(
        "playerPlayState",
        json!({ "paused": false, "echo": false, "snapshot": snapshot(&bench, RESUME_S, false, true) }),
    );
    bench.host.settle();
    // La salle l'attend : il est tenu en pause jusqu'à la reprise commune.
    assert_eq!(
        orders(&bench),
        [json!("pause")],
        "le lecteur du lanceur attend la reprise commune"
    );
    // 400 ms plus tard le port le dit « prêt » : Jellyfin l'apprend, le groupe peut repartir.
    bench.host.advance(420);
    bench.ask(
        "playerBuffering",
        json!({ "buffering": false, "snapshot": snapshot(&bench, RESUME_S, true, true) }),
    );
    bench.host.settle();
    let ready = readies(&bench);
    assert_eq!(ready.len(), 1, "{:?}", bench.paths());
    assert_eq!(ready[0]["PlaylistItemId"], PLAYLIST_ITEM);
    assert_eq!(ready[0]["IsPlaying"], false);
}

#[test]
fn what_jellyfin_hands_to_the_session_socket_still_reaches_the_library() {
    let bench = launching();
    let before = bench.host.sockets.opened().len();
    // Un ajout remis à la socket de la SÉANCE (la plus récemment active) : la bibliothèque le relaie.
    let session = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = heard.clone();
    bench.host.core().subscribe(move |json| {
        let event: Value = serde_json::from_str(json).unwrap_or(Value::Null);
        if event["domain"] == "library" {
            sink.borrow_mut().push(event["type"].clone());
        }
    });
    session.server_sends(
        &json!({ "MessageType": "LibraryChanged", "MessageId": "m", "Data": { "ItemsAdded": [ITEM] } }).to_string(),
    );
    bench.host.advance(5_000);
    assert_eq!(bench.host.sockets.opened().len(), before, "aucune socket de plus");
    assert!(
        heard.borrow().iter().any(|kind| kind == "homeUpdate"),
        "{:?}",
        heard.borrow()
    );
}
