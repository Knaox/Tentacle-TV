//! LE TITRE QUI ATTEND en direct, par la porte : choisi seul il ne se lance pas, la file d'avant se vide, l'invité
//! et l'arrivant l'apprennent par le porteur.

use serde_json::{Value, json};

use super::tests::{Bench, ITEM, PLAYLIST_ITEM};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const GROUP: &str = "0d3c1b5400004000800000000000a1b2";
const OTHER: &str = "00000000000000000000000000000810";

/// `listed` : qui Jellyfin compte dans le groupe quand on relit la liste.
fn group_where(participants: &[&str], listed: &'static [&'static str]) -> Bench {
    let host = TestHost::with_direct_session();
    host.http.handle(move |request| {
        (path_and_query(&request.url) == "/SyncPlay/List").then(|| {
            let groups = json!([{ "GroupId": GROUP, "GroupName": "Salon", "State": "Idle", "Participants": listed }]);
            Ok(json_response(200, &groups.to_string()))
        })
    });
    let bench = Bench::new(host);
    assert_eq!(
        bench.ask("syncplayCreate", json!({ "groupName": "Salon" }))["status"],
        "ok"
    );
    bench.update(
        "GroupJoined",
        json!({ "GroupId": GROUP, "GroupName": "Salon", "State": "Idle", "Participants": participants }),
    );
    bench
}

fn group_with(participants: &[&str]) -> Bench {
    group_where(participants, &["Knaoxtest"])
}

fn view(bench: &Bench) -> Value {
    bench.ask("sessionView", json!({}))["data"].clone()
}

fn queue(bench: &Bench, item: &str) {
    bench.update(
        "PlayQueue",
        json!({ "Reason": "NewPlaylist", "LastUpdate": "2026-11-13T00:51:27.9Z",
        "Playlist": [{ "ItemId": item, "PlaylistItemId": PLAYLIST_ITEM }], "PlayingItemIndex": 0,
        "StartPositionTicks": 0, "IsPlaying": false, "ShuffleMode": "Sorted", "RepeatMode": "RepeatNone" }),
    );
}

fn plays(bench: &Bench, item: &str) {
    bench.ask("engineMount", json!({ "device": "appareil-a" }));
    bench.ask("playerMounted", json!({ "mounted": true }));
    let props = json!({ "room": null, "isInGroup": false, "selfId": null, "itemId": item, "claimStartSeconds": 0.0 });
    bench.ask("engineRender", json!({ "props": props }));
    bench.host.settle();
}

fn quits(bench: &Bench) {
    bench.ask("playerMounted", json!({ "mounted": false }));
    bench.ask("engineUnmount", json!({}));
    bench.host.settle();
}

#[test]
fn alone_a_choice_waits_and_changing_ones_mind_launches_nothing() {
    let bench = group_with(&["Knaoxtest"]);
    assert_eq!(view(&bench)["choiceWaits"], true);
    for item in [ITEM, OTHER] {
        assert_eq!(bench.ask("sessionProgram", json!({ "itemId": item }))["status"], "ok");
        let view = view(&bench);
        assert_eq!(
            (&view["waitingItemId"], &view["choiceWaits"]),
            (&json!(item), &json!(true))
        );
    }
    assert!(!bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()));
    // Quelqu'un arrive : le titre attend toujours, mais le prochain choix part pour tous.
    bench.update("UserJoined", json!("Bob"));
    let there = view(&bench);
    assert_eq!(
        (&there["waitingItemId"], &there["choiceWaits"]),
        (&json!(OTHER), &json!(false))
    );
    // Il est lancé : plus rien n'attend.
    queue(&bench, OTHER);
    assert_eq!(view(&bench)["waitingItemId"], Value::Null);
}

#[test]
fn leaving_the_player_alone_empties_the_queue_and_keeps_the_title_on_the_programme() {
    let bench = group_with(&["Knaoxtest"]);
    plays(&bench, ITEM);
    queue(&bench, ITEM);
    // En lecture, l'épisode suivant s'enchaîne.
    assert_eq!(view(&bench)["choiceWaits"], false);
    quits(&bench);
    bench.host.advance(4_100);
    // Sans quoi Jellyfin la redirait à qui rejoint, et son lecteur s'ouvrirait seul.
    assert!(
        bench.paths().contains(&"/SyncPlay/Stop".to_owned()),
        "{:?}",
        bench.paths()
    );
    assert_eq!(view(&bench)["waitingItemId"], ITEM);
    // L'épisode suivant, lui, s'annonce avant : rien ne se vide.
    let bench = group_with(&["Knaoxtest"]);
    plays(&bench, ITEM);
    queue(&bench, ITEM);
    plays(&bench, OTHER);
    queue(&bench, OTHER);
    bench.host.advance(4_100);
    assert!(
        !bench.paths().contains(&"/SyncPlay/Stop".to_owned()),
        "{:?}",
        bench.paths()
    );
}

#[test]
fn a_doubt_about_being_alone_stops_nobody() {
    // La salle d'ici ne montre que moi, mais Jellyfin compte quelqu'un d'autre : rien ne part.
    let bench = group_where(&["Knaoxtest"], &["Knaoxtest", "Bob"]);
    plays(&bench, ITEM);
    queue(&bench, ITEM);
    quits(&bench);
    bench.host.advance(5_000);
    assert!(
        !bench.paths().contains(&"/SyncPlay/Stop".to_owned()),
        "{:?}",
        bench.paths()
    );
    // Quelqu'un est là : ni en quittant le lecteur, ni en mettant un titre au programme.
    let bench = group_with(&["Knaoxtest", "Bob"]);
    plays(&bench, ITEM);
    queue(&bench, ITEM);
    quits(&bench);
    bench.host.advance(5_000);
    bench.ask("sessionProgram", json!({ "itemId": OTHER }));
    bench.host.advance(1_000);
    assert!(
        !bench.paths().contains(&"/SyncPlay/Stop".to_owned()),
        "{:?}",
        bench.paths()
    );
}

#[test]
fn who_joins_while_a_title_waits_learns_it_from_the_list_of_groups() {
    let host = TestHost::with_direct_session();
    let carrier = format!("Invitation → Knaoxtest | Salon | titre:{ITEM} | tentacle:1:{GROUP}");
    // Ses droits, servis : les redemander à un Jellyfin muet ferait passer du temps à chaque regard sur la salle.
    let me = json!({ "Id": "moi", "Name": "Knaoxtest", "Policy": { "SyncPlayAccess": "CreateAndJoinGroups" } });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    host.http.handle(move |request| {
        (path_and_query(&request.url) == "/SyncPlay/List").then(|| {
            let groups = json!([
                { "GroupId": GROUP, "GroupName": "Salon", "State": "Idle", "Participants": ["Bob", "Knaoxtest"] },
                { "GroupId": "aa000000000000000000000000000001", "GroupName": carrier, "State": "Idle",
                  "Participants": ["Bob"] }
            ]);
            Ok(json_response(200, &groups.to_string()))
        })
    });
    let bench = Bench::new(host);
    let joined = bench.ask("syncplayJoin", json!({ "groupId": GROUP }));
    assert_eq!(joined["status"], "ok", "{joined}");
    bench.update(
        "GroupJoined",
        json!({ "GroupId": GROUP, "GroupName": "Salon", "State": "Idle", "Participants": ["Bob", "Knaoxtest"] }),
    );
    assert_eq!(view(&bench)["waitingItemId"], Value::Null);
    bench.host.advance(1_300);
    let view = view(&bench);
    assert_eq!(
        (&view["waitingItemId"], &view["choiceWaits"]),
        (&json!(ITEM), &json!(false))
    );
    assert!(!bench.paths().contains(&"/SyncPlay/SetNewQueue".to_owned()));
}
