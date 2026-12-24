//! Ce que Jellyfin aurait dû dire et n'a pas dit : réparé par une socket neuve, sinon dit à l'écran.

use serde_json::{Value, json};

use super::tests::{Bench, ITEM};
use crate::host::testing::TestHost;

const OTHER: &str = "00000000000000000000000000000810";

fn said(bench: &Bench) -> Vec<Value> {
    let events = bench.drain();
    let session = events.iter().filter(|(_, event)| event["type"] == "session");
    session.map(|(_, event)| event.clone()).collect()
}

/// Les clés des avis dits depuis la dernière lecture.
fn notices(events: &[Value]) -> Vec<String> {
    let toasts = events.iter().filter_map(|event| event["toasts"].as_array());
    toasts
        .flatten()
        .filter_map(|toast| toast["key"].as_str().map(str::to_owned))
        .collect()
}

fn count(bench: &Bench, path: &str) -> usize {
    bench.paths().iter().filter(|asked| *asked == path).count()
}

fn opens(bench: &Bench, item: &str) {
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": item, "claimStartSeconds": 0.0 });
    bench.ask("engineRender", json!({ "props": props }));
    bench.host.settle();
}

#[test]
fn an_entry_the_socket_does_not_say_is_asked_again_by_a_new_one() {
    let bench = Bench::new(TestHost::with_direct_session());
    assert_eq!(bench.ask("syncplayJoin", json!({ "groupId": "g1" }))["status"], "ok");
    bench.says_the_group_again(ITEM, 0);
    bench.host.advance(4_000);
    assert_eq!(bench.host.sockets.opened().len(), 2, "une socket neuve");
    assert_eq!(count(&bench, "/SyncPlay/Join"), 2);
    assert_eq!(bench.ask("syncplayRoom", json!({}))["data"]["groupId"], "g1");
    assert!(notices(&said(&bench)).is_empty(), "réparé : rien à dire");
}

#[test]
fn an_entry_never_said_is_left_and_told() {
    let bench = Bench::new(TestHost::with_direct_session());
    bench.ask("syncplayCreate", json!({ "groupName": "Salon" }));
    bench.host.advance(8_000);
    assert_eq!(
        count(&bench, "/SyncPlay/Leave"),
        1,
        "pas de groupe fantôme chez Jellyfin"
    );
    assert_eq!(notices(&said(&bench)), ["channelSilent"]);
    let last = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    assert!(last.closed().is_some());
}

#[test]
fn a_channel_that_never_opens_is_told_with_what_to_do() {
    let bench = Bench::new(TestHost::with_direct_session());
    for _ in 0..8 {
        bench.host.sockets.refuse_next(crate::host::SocketError::Refused(502));
    }
    let reply = bench.ask("syncplayJoin", json!({ "groupId": "g1" }));
    assert_eq!(reply["code"], "wt_channel_closed", "{reply}");
    assert_eq!(notices(&said(&bench)), ["channelBlocked"]);
}

#[test]
fn a_group_whose_title_is_not_mine_says_so_and_holds_nothing() {
    let bench = Bench::new(TestHost::with_direct_session());
    bench.ask("syncplayJoin", json!({ "groupId": "g1" }));
    bench.update("LibraryAccessDenied", json!(""));
    assert_eq!(notices(&said(&bench)), ["joinNoAccess"]);
    let last = bench.host.sockets.last().unwrap_or_else(|| panic!("aucune socket"));
    assert!(last.closed().is_some());
    bench.host.advance(20_000);
    assert_eq!(count(&bench, "/SyncPlay/Join"), 1, "rien n'est redemandé");
}

#[test]
fn a_silent_socket_is_replaced_and_the_group_found_again() {
    let bench = Bench::in_a_group();
    // Cinq minutes dans la salle sans que personne ne fasse rien.
    bench.host.advance(300_000);
    assert_eq!(bench.host.sockets.opened().len(), 1, "elle répond : rien ne bouge");
    bench.deaf.set(true);
    bench.host.advance(32_000);
    assert!(bench.host.sockets.opened().len() >= 2);
    assert!(count(&bench, "/SyncPlay/Join") >= 1);
}

#[test]
fn a_title_launched_on_a_dead_socket_is_launched_again_once_then_told() {
    let bench = Bench::in_a_group();
    said(&bench);
    bench.deaf.set(true);
    opens(&bench, OTHER);
    assert_eq!(count(&bench, "/SyncPlay/SetNewQueue"), 1);
    // 3 s sans file, 2 s sans signe de vie : une socket neuve, le retour dans le groupe, le titre relancé.
    bench.host.advance(5_500);
    assert_eq!(bench.host.sockets.opened().len(), 2);
    assert_eq!(count(&bench, "/SyncPlay/SetNewQueue"), 2);
    let paths = bench.paths();
    let back = paths.iter().rposition(|path| path == "/SyncPlay/Join");
    let launched = paths.iter().rposition(|path| path == "/SyncPlay/SetNewQueue");
    assert!(back.is_some() && back < launched, "{paths:?}");
    // Toujours rien : dit, et plus rien ne se relance.
    bench.host.advance(6_000);
    assert_eq!(notices(&said(&bench)), ["channelSilent"]);
    assert_eq!(count(&bench, "/SyncPlay/SetNewQueue"), 2);
}

#[test]
fn joining_the_playback_asks_the_group_again_then_opens_its_title() {
    let bench = Bench::in_a_group();
    bench.says_the_group_again(OTHER, 90_000_000);
    said(&bench);
    let reply = bench.ask("sessionJoinPlayback", json!({}));
    assert_eq!(reply["status"], "ok", "{reply}");
    let events = said(&bench);
    let follow = events.iter().rev().find_map(|event| {
        let follow = &event["follow"];
        (!follow.is_null()).then(|| follow["itemId"].clone())
    });
    // Le titre et la place que le groupe a MAINTENANT, pas ceux que l'appareil croyait.
    assert_eq!(follow, Some(json!(OTHER)));
    let room = bench.ask("syncplayRoom", json!({}));
    assert_eq!(room["data"]["positionTicks"], 90_000_000.0, "{room}");
}

#[test]
fn joining_the_playback_of_a_mute_group_says_why_and_opens_nothing() {
    let bench = Bench::in_a_group();
    said(&bench);
    let reply = bench.ask("sessionJoinPlayback", json!({}));
    assert_eq!(reply["code"], "wt_channel_silent", "{reply}");
    let events = said(&bench);
    assert_eq!(notices(&events), ["channelSilent"]);
    assert!(events.iter().all(|event| event["follow"].is_null()));
}
