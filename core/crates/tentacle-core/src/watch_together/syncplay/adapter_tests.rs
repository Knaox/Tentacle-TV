//! L'adaptateur SyncPlay, éprouvé sur ce que le code de Jellyfin dit du protocole
//! (voir `mod.rs`) : chaque commande donne l'état de salle attendu, chaque
//! message du moteur l'appel SyncPlay attendu.

use serde_json::json;

use super::super::messages::WtClientMessage;
use super::adapter::SyncPlayAdapter;
use super::wire::{CommandKind, GroupState, GroupUpdate, SendCommand, SyncPlayCall};

pub(super) const T: f64 = 1_794_000_000_000.0;

pub(super) fn joined() -> SyncPlayAdapter {
    let mut adapter = SyncPlayAdapter::new("id-alice", "Alice", "dev1");
    let update = GroupUpdate::GroupJoined {
        group_id: "g".into(),
        group_name: "Salon".into(),
        state: GroupState::Idle,
        participants: vec!["Alice".into(), "Bob".into()],
    };
    adapter.on_group_update(&update, T);
    let queue = GroupUpdate::PlayQueue {
        item_id: Some("item".into()),
        playlist_item_id: Some("pl-1".into()),
        start_position_ticks: 6_000_000_000.0,
        is_playing: false,
        new_playlist: true,
    };
    adapter.on_group_update(&queue, T);
    adapter
}

pub(super) fn command(kind: CommandKind, when_ms: f64, position_ticks: f64) -> SendCommand {
    SendCommand {
        playlist_item_id: "pl-1".into(),
        when_ms,
        position_ticks: Some(position_ticks),
        kind,
        emitted_at_ms: T,
    }
}

pub(super) fn paths(calls: &[SyncPlayCall]) -> Vec<&'static str> {
    calls.iter().map(|call| call.path).collect()
}

#[test]
fn outside_a_group_there_is_no_room_and_nothing_is_sent() {
    let mut adapter = SyncPlayAdapter::new("id-alice", "Alice", "dev1");
    assert_eq!(adapter.room(), None);
    assert_eq!(adapter.on_command(&command(CommandKind::Pause, T, 0.0), T), None);
    assert!(
        adapter
            .translate(&WtClientMessage::Pause { position_ticks: 0.0 }, T)
            .is_empty()
    );
}

#[test]
fn a_new_title_makes_the_room_wait_for_my_ready() {
    let adapter = joined();
    let room = adapter.room().unwrap();
    assert_eq!(room.item_id.as_deref(), Some("item"));
    assert!(room.paused && room.pause_reason_is("buffering"));
    // Les participants ne sont dits que par leur nom : le mien porte mon identifiant.
    assert_eq!(
        room.members.iter().map(|m| m.user_id.as_str()).collect::<Vec<_>>(),
        ["id-alice", "Bob"]
    );
    assert_eq!(room.waiting_for_user_ids, ["id-alice"]);
    assert_eq!((room.barrier_id, room.all_ready), (Some(1.0), Some(false)));
    assert_eq!(room.position_ticks, 6_000_000_000.0);
}

#[test]
fn a_dated_unpause_is_a_scheduled_resume() {
    let mut adapter = joined();
    let before = adapter.room().unwrap().epoch;
    let change = adapter
        .on_command(&command(CommandKind::Unpause, T + 1_000.0, 6_000_000_000.0), T + 20.0)
        .unwrap();
    assert_eq!(change.cause, "schedule");
    let room = change.state;
    assert!(!room.paused && room.pause_reason.is_none() && room.waiting_for_user_ids.is_empty());
    // L'ancre est l'heure du SERVEUR à laquelle repartir — encore à venir.
    assert_eq!(
        (room.state_at_server_time, room.barrier_id, room.all_ready),
        (T + 1_000.0, None, Some(true))
    );
    assert_eq!(room.epoch, before + 1.0);
    // Reçue après son heure, c'est une lecture, plus une reprise à planifier.
    let late = adapter
        .on_command(
            &command(CommandKind::Unpause, T + 1_000.0, 6_000_000_000.0),
            T + 1_300.0,
        )
        .unwrap();
    assert_eq!(late.cause, "play");
}

#[test]
fn a_seek_is_a_barrier_on_its_target_and_my_own_seek_is_recognised() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 6_000_000_000.0), T);
    let mine = WtClientMessage::Seek {
        position_ticks: 9_000_000_000.0,
        seek_token: Some("dev1:7".into()),
    };
    let calls = adapter.translate(&mine, T);
    assert_eq!(
        (calls[0].path, &calls[0].body),
        ("/SyncPlay/Seek", &json!({ "PositionTicks": 9000000000_i64 }))
    );
    let change = adapter
        .on_command(&command(CommandKind::Seek, T + 50.0, 9_000_000_000.0), T + 60.0)
        .unwrap();
    assert_eq!(change.cause, "seek");
    let room = change.state;
    assert!(room.paused && room.pause_reason_is("buffering"));
    assert_eq!(
        (room.wait_cause.as_deref(), room.position_ticks),
        (Some("seek"), 9_000_000_000.0)
    );
    assert_eq!(
        (room.waiting_for_user_ids.as_slice(), room.barrier_id),
        (["id-alice".to_owned()].as_slice(), Some(2.0))
    );
    assert_eq!(room.seek_token.as_deref(), Some("dev1:1"));
    // Le seek d'un autre ne porte pas mon jeton.
    let other = adapter
        .on_command(&command(CommandKind::Seek, T + 90.0, 100.0), T + 95.0)
        .unwrap();
    assert_eq!((other.state.seek_token, other.state.barrier_id), (None, Some(3.0)));
}

#[test]
fn a_pause_takes_the_position_the_server_froze() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    adapter.on_group_update(
        &GroupUpdate::StateUpdate {
            state: GroupState::Paused,
            reason: "Pause".into(),
        },
        T + 4_000.0,
    );
    let change = adapter
        .on_command(&command(CommandKind::Pause, T + 4_000.0, 40_000_000.0), T + 4_030.0)
        .unwrap();
    assert_eq!(change.cause, "pause");
    assert!(change.state.paused && change.state.pause_reason_is("user"));
    assert_eq!(
        (change.state.position_ticks, change.state.all_ready),
        (40_000_000.0, Some(true))
    );
}

#[test]
fn my_pause_freezes_the_group_then_settles_it_on_my_position() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    // Jellyfin fige la pause là où LUI en est ; un seek sur MA position y cale ensuite tout le
    // groupe, qui reste en pause — comme la salle du serveur Tentacle.
    let calls = adapter.translate(
        &WtClientMessage::Pause {
            position_ticks: 40_250_000.0,
        },
        T + 4_000.0,
    );
    assert_eq!(paths(&calls), ["/SyncPlay/Pause", "/SyncPlay/Seek"]);
    assert_eq!(calls[1].body, serde_json::json!({ "PositionTicks": 40250000_i64 }));
    // Les deux échos sont les miens, et ce seek n'est pas un saut de l'utilisateur.
    assert!(
        adapter
            .on_command(&command(CommandKind::Pause, T + 4_020.0, 40_400_000.0), T + 4_040.0)
            .unwrap()
            .own
    );
    let settled = adapter
        .on_command(&command(CommandKind::Seek, T + 4_025.0, 40_250_000.0), T + 4_045.0)
        .unwrap();
    assert!(settled.own && settled.state.paused);
    assert_eq!(
        (settled.state.position_ticks, settled.state.seek_token),
        (40_250_000.0, None)
    );
}

#[test]
fn leaving_the_group_leaves_no_room() {
    let mut adapter = joined();
    assert_eq!(adapter.on_group_update(&GroupUpdate::Gone, T), None);
    assert_eq!(adapter.room(), None);
    let members = |adapter: &SyncPlayAdapter| adapter.room().map(|room| room.members.len());
    let mut adapter = joined();
    adapter.on_group_update(&GroupUpdate::UserLeft { username: "Bob".into() }, T);
    assert_eq!(members(&adapter), Some(1));
    let joined = adapter
        .on_group_update(
            &GroupUpdate::UserJoined {
                username: "Chloé".into(),
            },
            T,
        )
        .unwrap();
    assert_eq!((joined.cause, joined.state.members.len()), ("join", 2));
}

#[test]
fn a_state_update_that_changes_nothing_in_the_room_is_not_rebroadcast() {
    let mut adapter = joined();
    let state = |state: GroupState, reason: &str| GroupUpdate::StateUpdate {
        state,
        reason: reason.into(),
    };
    // Reprise : la commande dit tout ; la mise à jour d'état qui la suit ne redit rien.
    adapter.on_command(&command(CommandKind::Unpause, T + 500.0, 6_000_000_000.0), T + 20.0);
    let epoch = adapter.room().unwrap().epoch;
    assert_eq!(
        adapter.on_group_update(&state(GroupState::Playing, "Ready"), T + 60.0),
        None
    );
    assert_eq!(adapter.room().unwrap().epoch, epoch);
    // Pause, puis seek : de même.
    adapter.on_command(&command(CommandKind::Pause, T + 4_000.0, 6_035_000_000.0), T + 4_020.0);
    assert_eq!(
        adapter.on_group_update(&state(GroupState::Paused, "Pause"), T + 4_030.0),
        None
    );
    adapter.on_command(&command(CommandKind::Seek, T + 5_000.0, 9_000_000_000.0), T + 5_020.0);
    assert_eq!(
        adapter.on_group_update(&state(GroupState::Waiting, "Seek"), T + 5_030.0),
        None
    );
    // Mais un état qui change la salle (le groupe se met à attendre) est bien dit.
    let mut playing = joined();
    playing.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    assert!(
        playing
            .on_group_update(&state(GroupState::Waiting, "Buffer"), T + 1_000.0)
            .is_some()
    );
}

#[test]
fn my_account_leaving_from_another_device_does_not_take_me_out() {
    let mut adapter = joined();
    let left = |username: &str| GroupUpdate::UserLeft {
        username: username.into(),
    };
    adapter.on_group_update(&left("Alice"), T);
    adapter.on_group_update(&left("Bob"), T);
    let room = adapter.room().unwrap_or_else(|| panic!("hors du groupe"));
    let names: Vec<&str> = room.members.iter().map(|member| member.username.as_str()).collect();
    assert_eq!(names, ["Alice"]);
}
