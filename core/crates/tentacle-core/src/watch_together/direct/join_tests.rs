//! REJOINDRE un groupe qui joue, en direct : l'appareil ne dit pas « ne m'attendez pas » en entrant —
//! Jellyfin relançait alors la lecture des autres avant son arrivée, et son lecteur s'ouvrait en
//! lecture (banc à deux apps du 24/11 : 360 ms jouées seul, puis recalé). Le garde-fou (un appareil
//! qui ne suit pas le titre ne retient pas le groupe) ne joue qu'après un délai, sans lecteur ouvert.

use serde_json::{Value, json};

use super::tests::{Bench, ITEM, PLAYLIST_ITEM, rooms};
use crate::host::testing::TestHost;

/// Entre dans le groupe `g1`, qui joue un titre à 12 s : Jellyfin dit le groupe puis sa file.
fn joined() -> Bench {
    let bench = Bench::new(TestHost::with_direct_session());
    let reply = bench.ask("syncplayJoin", json!({ "groupId": "g1" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    bench.update(
        "GroupJoined",
        json!({ "GroupId": "g1", "GroupName": "Salon", "State": "Playing",
        "Participants": ["Knaoxtest2", "Knaoxtest"], "LastUpdatedAt": "2026-11-13T00:51:25.206Z" }),
    );
    bench.update(
        "PlayQueue",
        json!({ "Reason": "NewPlaylist", "LastUpdate": "2026-11-13T00:51:25.9Z",
        "Playlist": [{ "ItemId": ITEM, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
        "StartPositionTicks": 120_000_000, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }),
    );
    bench
}

fn ignore_waits(bench: &Bench) -> Vec<Value> {
    let calls = bench.calls.borrow();
    let waits = calls.iter().filter(|(path, _)| path == "/SyncPlay/SetIgnoreWait");
    waits.map(|(_, body)| body["IgnoreWait"].clone()).collect()
}

#[test]
fn joining_a_playing_group_keeps_it_waiting_for_my_player_which_opens_paused() {
    let bench = joined();
    assert_eq!(bench.paths(), ["/SyncPlay/Join"], "rien d'autre en entrant");
    // La salle m'attend : mon lecteur s'ouvrira EN PAUSE, à la position du groupe.
    let said = rooms(&bench.drain());
    let room = &said.last().unwrap_or_else(|| panic!("aucune salle dite"))["room"];
    assert_eq!(
        (&room["paused"], &room["positionTicks"]),
        (&json!(true), &json!(120_000_000.0))
    );
    // Mon lecteur s'ouvre sur le titre du groupe : « je regarde », puis « prêt ».
    bench.ask("engineMount", json!({ "device": "appareil-b" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let snapshot = json!({ "positionSeconds": 12.0, "paused": true, "mediaReady": true, "seeking": false, "atMs": bench.host.now_ms() });
    bench.ask("playerSnapshot", json!({ "snapshot": snapshot }));
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": ITEM, "claimStartSeconds": null });
    bench.ask("engineRender", json!({ "props": props }));
    bench.host.settle();
    // Le garde-fou ne joue pas : un lecteur regarde.
    bench.host.advance(10_000);
    assert_eq!(ignore_waits(&bench), [json!(false)], "{:?}", bench.paths());
    assert!(
        bench.paths().contains(&"/SyncPlay/Ready".to_owned()),
        "{:?}",
        bench.paths()
    );
}

#[test]
fn a_member_who_joins_without_opening_a_player_stops_holding_the_group_after_the_grace() {
    let bench = joined();
    bench.host.advance(7_900);
    assert!(ignore_waits(&bench).is_empty(), "trop tôt : {:?}", bench.paths());
    bench.host.advance(200);
    assert_eq!(ignore_waits(&bench), [json!(true)]);
}
