//! Le salon en direct : la règle pure, puis la porte sur un faux Jellyfin.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::super::direct::session::SyncPlayGroup;
use super::super::model::WtRoomState;
use super::super::presentation::WtAccess;
use super::model::{LobbyPhase, lobby_of};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn group(id: &str, name: &str, state: &str, participants: &[&str]) -> SyncPlayGroup {
    SyncPlayGroup {
        group_id: id.to_owned(),
        group_name: name.to_owned(),
        state: state.to_owned(),
        participants: participants.iter().map(|name| (*name).to_owned()).collect(),
    }
}

fn room(group_id: &str) -> WtRoomState {
    WtRoomState {
        group_id: group_id.to_owned(),
        ..WtRoomState::default()
    }
}

#[test]
fn own_group_first_then_the_playing_ones_in_jellyfin_order() {
    let groups = vec![
        group("a", "Calme", "Idle", &[]),
        group("b", "  Film du soir ", "Playing", &["Knaoxtest2"]),
        group("c", "Mien", "Paused", &["Knaoxtest"]),
        group("", "illisible", "Idle", &[]),
        group("d", "Attente", "Waiting", &[]),
    ];
    let lobby = lobby_of(WtAccess::Full, groups, Some(room("c")));
    let order: Vec<&str> = lobby.groups.iter().map(|group| group.group_id.as_str()).collect();
    assert_eq!(order, ["c", "b", "d", "a"]);
    assert!(lobby.groups[0].mine && !lobby.groups[0].joinable);
    assert!(lobby.groups[1].joinable);
    assert_eq!(lobby.groups[1].name, "Film du soir");
    assert_eq!(lobby.groups[1].phase, LobbyPhase::Playing);
    assert_eq!(lobby.groups[1].phase_label_key, "direct.phasePlaying");
    // Déjà dans un groupe : « Créer » ne s'offre plus.
    assert!(!lobby.may_create);
}

#[test]
fn the_account_rights_decide_what_the_lobby_offers() {
    let groups = || vec![group("a", "Salon", "Playing", &[]), group("b", "", "Bizarre", &[])];
    let full = lobby_of(WtAccess::Full, groups(), None);
    assert!(full.may_create && full.may_join);
    assert_eq!(full.groups[1].phase, LobbyPhase::Other);
    let join_only = lobby_of(WtAccess::JoinOnly, groups(), None);
    assert!(!join_only.may_create && join_only.may_join);
    assert!(join_only.groups.iter().all(|group| group.joinable));
    // « Interdit » : aucune trace — ni groupe, ni geste.
    let none = lobby_of(WtAccess::None, groups(), None);
    assert!(!none.may_create && !none.may_join && none.groups.is_empty());
}

/// Un faux Jellyfin : la politique du compte, la liste des groupes, les POST de SyncPlay notés.
fn fake(host: &TestHost, sync_play_access: &str) -> Rc<RefCell<Vec<(String, Value)>>> {
    let posts = Rc::new(RefCell::new(Vec::new()));
    let seen = posts.clone();
    let access = sync_play_access.to_owned();
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        if path == "/Users/Me" {
            let me = json!({ "Id": "u1", "Name": "Knaoxtest", "Policy": { "SyncPlayAccess": access } });
            return Some(Ok(json_response(200, &me.to_string())));
        }
        if path == "/SyncPlay/List" {
            let list =
                json!([{ "GroupId": "g1", "GroupName": "Salon", "State": "Playing", "Participants": ["Knaoxtest2"] }]);
            return Some(Ok(json_response(200, &list.to_string())));
        }
        if request.method == HttpMethod::Post && path.starts_with("/SyncPlay/") {
            let body = request
                .body
                .as_deref()
                .and_then(|bytes| serde_json::from_slice(bytes).ok());
            seen.borrow_mut().push((path, body.unwrap_or(Value::Null)));
            return Some(Ok(json_response(204, "")));
        }
        None
    });
    posts
}

fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("watchTogether"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

#[test]
fn the_door_renders_the_lobby_from_jellyfin() {
    let host = TestHost::with_direct_session();
    fake(&host, "JoinGroups");
    let reply = ask(&host, "syncplayLobby", json!({}));
    assert_eq!(reply["status"], "ok", "{reply}");
    let data = &reply["data"];
    assert_eq!(data["access"], "joinOnly");
    assert_eq!(data["mayCreate"], false);
    assert_eq!(data["groups"][0]["groupId"], "g1");
    assert_eq!(data["groups"][0]["phase"], "playing");
    assert_eq!(data["groups"][0]["joinable"], true);
    assert!(data.get("room").is_none(), "{data}");
}

#[test]
fn starting_from_a_detail_page_creates_the_group_then_queues_the_title() {
    let host = TestHost::with_direct_session();
    let posts = fake(&host, "CreateAndJoinGroups");
    let reply = ask(
        &host,
        "syncplayStart",
        json!({ "groupName": "Salon de Knaoxtest", "itemId": "it1" }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    let posts = posts.borrow();
    assert_eq!(
        posts[0],
        ("/SyncPlay/New".to_owned(), json!({ "GroupName": "Salon de Knaoxtest" }))
    );
    // Entré sans lecteur ouvert : le groupe ne l'attend pas (le moteur dira « je regarde » à l'ouverture).
    assert_eq!(
        posts[1],
        ("/SyncPlay/SetIgnoreWait".to_owned(), json!({ "IgnoreWait": true }))
    );
    assert_eq!(
        posts[2],
        (
            "/SyncPlay/SetNewQueue".to_owned(),
            json!({ "PlayingQueue": ["it1"], "PlayingItemPosition": 0, "StartPositionTicks": 0 })
        )
    );
}

#[test]
fn without_the_right_nothing_is_created_and_outside_a_group_nothing_is_queued() {
    let host = TestHost::with_direct_session();
    let posts = fake(&host, "JoinGroups");
    let reply = ask(&host, "syncplayStart", json!({ "groupName": "Salon", "itemId": "it1" }));
    assert_eq!(reply["status"], "refused");
    assert_eq!(reply["code"], "wt_not_allowed");
    let reply = ask(&host, "syncplaySetItem", json!({ "itemId": "it1" }));
    assert_eq!(reply["code"], "wt_no_group");
    assert!(posts.borrow().is_empty());
}

#[test]
fn with_a_tentacle_server_the_direct_lobby_is_not_there() {
    let host = TestHost::with_server_session();
    let reply = ask(&host, "syncplayLobby", json!({}));
    assert_eq!(reply["status"], "refused", "{reply}");
}
