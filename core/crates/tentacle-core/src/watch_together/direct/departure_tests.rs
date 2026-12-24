//! LES DÉPARTS en direct (« le Watch Together ne se lançait pas pour le player 2 quand le player 1
//! lançait », 24/12) : ce que le banc à deux apps a montré, rejoué par la porte — un second film, un
//! film relancé, un titre refusé à l'autre, une socket tombée, « Regarder ensemble » d'une fiche.

use serde_json::{Value, json};

use super::tests::{Bench, ITEM, PLAYLIST_ITEM, rooms};
use crate::host::testing::TestHost;

const OTHER: &str = "00000000000000000000000000000810";

fn queue(bench: &Bench, reason: &str, item: &str) {
    bench.update(
        "PlayQueue",
        json!({ "Reason": reason, "LastUpdate": "2026-11-13T00:51:27.9Z",
        "Playlist": [{ "ItemId": item, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
        "StartPositionTicks": 50_000_000, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }),
    );
}

/// Le titre que la dernière salle dite fait suivre ; rien : l'écran ne bouge pas.
fn followed(bench: &Bench) -> Option<Value> {
    let said = rooms(&bench.drain());
    let follow = said.last()?["effects"]["follow"].clone();
    (!follow.is_null()).then_some(follow)
}

/// Le lecteur de l'appareil s'ouvre sur ce titre (`claim` : sa reprise, une fois le titre chargé).
fn opens(bench: &Bench, item: &str, claim: Value) {
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": item, "claimStartSeconds": claim });
    bench.ask("engineRender", json!({ "props": props }));
    bench.host.settle();
}

fn closes(bench: &Bench) {
    bench.ask("playerMounted", json!({ "mounted": false }));
    bench.ask("engineUnmount", json!({}));
    bench.host.settle();
}

fn since(bench: &Bench, before: usize) -> Vec<String> {
    bench.paths().split_off(before)
}

fn notices(bench: &Bench) -> Vec<Value> {
    let events = bench.drain();
    let session = events.iter().filter(|(_, event)| event["type"] == "session");
    session
        .flat_map(|(_, event)| event["toasts"].as_array().cloned().unwrap_or_default())
        .collect()
}

#[test]
fn a_second_title_takes_everyone_even_those_who_had_left_the_player() {
    let bench = Bench::in_a_group();
    assert_eq!(
        followed(&bench).map(|follow| follow["itemId"].clone()),
        Some(json!(ITEM))
    );
    // Le film fini, l'appareil est revenu à l'accueil ; un autre membre en lance un second.
    queue(&bench, "NewPlaylist", OTHER);
    let follow = followed(&bench).unwrap_or_else(|| panic!("le second film ne se suit pas"));
    assert_eq!(follow, json!({ "itemId": OTHER, "firstLaunch": true }));
    // Le même film RELANCÉ part aussi ; une simple correction de la file, non.
    queue(&bench, "NewPlaylist", OTHER);
    assert_eq!(
        followed(&bench).map(|follow| follow["itemId"].clone()),
        Some(json!(OTHER))
    );
    queue(&bench, "SetCurrentItem", OTHER);
    assert_eq!(followed(&bench), None);
}

#[test]
fn a_launch_asks_to_be_waited_for_first_and_says_nothing_of_the_former_title() {
    let bench = Bench::in_a_group();
    let before = bench.paths().len();
    opens(&bench, OTHER, json!(0.0));
    assert_eq!(
        since(&bench, before),
        [
            "/SyncPlay/SetIgnoreWait",
            "/SyncPlay/SetNewQueue",
            "/SyncPlay/SetIgnoreWait"
        ],
        "ni « je charge » ni « prêt » avant la nouvelle file : ils porteraient l'ancien titre"
    );
    let ignored: Vec<Value> = bench.calls.borrow()[before..]
        .iter()
        .filter_map(|(_, body)| body.get("IgnoreWait").cloned())
        .collect();
    assert_eq!(ignored, [json!(false), json!(false)]);
}

#[test]
fn opening_the_title_of_the_group_by_oneself_launches_it_again_for_all_but_joining_does_not() {
    let bench = Bench::in_a_group();
    // Mené au titre par la salle : l'ouvrir ne relance rien.
    let before = bench.paths().len();
    opens(&bench, ITEM, Value::Null);
    assert!(!since(&bench, before).contains(&"/SyncPlay/SetNewQueue".to_owned()));
    closes(&bench);
    // « Rejoindre » : pas davantage.
    bench.says_the_group_again(ITEM, 50_000_000);
    bench.ask("sessionJoinPlayback", json!({}));
    let before = bench.paths().len();
    opens(&bench, ITEM, Value::Null);
    assert!(!since(&bench, before).contains(&"/SyncPlay/SetNewQueue".to_owned()));
    closes(&bench);
    // « Lancer pour tous », ou « Lire » : le titre repart pour tout le groupe, là où il en est.
    let before = bench.paths().len();
    opens(&bench, ITEM, Value::Null);
    bench.host.advance(1_600);
    assert!(
        since(&bench, before).contains(&"/SyncPlay/SetNewQueue".to_owned()),
        "{:?}",
        since(&bench, before)
    );
    let last = bench
        .calls
        .borrow()
        .iter()
        .rfind(|(path, _)| path == "/SyncPlay/SetNewQueue")
        .cloned();
    let (_, body) = last.unwrap_or_default();
    assert_eq!(
        (&body["PlayingQueue"], &body["StartPositionTicks"]),
        (&json!([ITEM]), &json!(50_000_000))
    );
}

#[test]
fn a_title_jellyfin_refuses_to_the_group_is_said_to_the_launcher() {
    let bench = Bench::in_a_group();
    bench.update("UserJoined", json!("Knaoxtest2"));
    opens(&bench, OTHER, json!(0.0));
    bench.drain();
    // Jellyfin a répondu 204 et se tait : Knaoxtest2 n'a pas accès à ce titre.
    bench.host.advance(4_000);
    let said = notices(&bench);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(
        (&said[0]["key"], &said[0]["params"]["name"]),
        (&json!("memberCantPlay"), &json!("Knaoxtest2"))
    );
    // La file arrivée, il n'y a rien à dire.
    closes(&bench);
    opens(&bench, OTHER, json!(0.0));
    queue(&bench, "NewPlaylist", OTHER);
    bench.drain();
    bench.host.advance(4_000);
    assert!(notices(&bench).is_empty());
}

#[test]
fn a_device_whose_socket_fell_goes_back_into_its_group() {
    let bench = Bench::in_a_group();
    let before = bench.paths().len();
    let socket = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    socket.drops();
    bench.host.advance(1_500);
    // Jellyfin l'avait sorti du groupe : il y revient ; sans lecteur ouvert, on ne l'attend pas.
    assert_eq!(since(&bench, before), ["/SyncPlay/Join", "/SyncPlay/SetIgnoreWait"]);
    assert_eq!(bench.calls.borrow()[before].1, json!({ "GroupId": "g1" }));
    bench.drain();
    // Jellyfin redit la file : le film déjà connu ne tire pas l'appareil dans le lecteur…
    queue(&bench, "NewPlaylist", ITEM);
    assert_eq!(followed(&bench), None);
    // … mais celui lancé pendant la coupure, si.
    bench
        .host
        .sockets
        .last()
        .unwrap_or_else(|| panic!("aucune socket"))
        .drops();
    bench.host.advance(1_500);
    bench.drain();
    queue(&bench, "NewPlaylist", OTHER);
    assert_eq!(
        followed(&bench).map(|follow| follow["itemId"].clone()),
        Some(json!(OTHER))
    );
}

#[test]
fn a_launch_refused_because_the_device_is_out_of_the_group_is_asked_again_from_inside() {
    let bench = Bench::in_a_group();
    bench.outside.set(true);
    let before = bench.paths().len();
    opens(&bench, OTHER, json!(0.0));
    let said = since(&bench, before);
    let back = said.iter().position(|path| path == "/SyncPlay/Join");
    let launched = said.iter().rposition(|path| path == "/SyncPlay/SetNewQueue");
    assert!(back.is_some() && back < launched, "{said:?}");
}

#[test]
fn watching_together_from_a_page_puts_the_title_on_the_programme_without_launching_it() {
    let bench = Bench::new(TestHost::with_direct_session());
    let reply = bench.ask("sessionCreate", json!({ "itemId": ITEM, "groupName": "Salon" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    bench.update(
        "GroupJoined",
        json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Idle",
        "Participants": ["Knaoxtest"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
    );
    let view = bench.ask("sessionView", json!({}));
    let room = &view["data"]["room"];
    assert_eq!(room["itemId"], ITEM, "{view}");
    assert_eq!(
        room["members"][0]["inPlayback"], false,
        "personne ne regarde encore : {room}"
    );
    assert!(!bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()));
    // « Lancer pour tous » : le titre part, à la reprise du lanceur.
    opens(&bench, ITEM, json!(12.0));
    assert!(
        bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()),
        "{:?}",
        bench.paths()
    );
}
