//! Ce que le moteur dit, traduit en appels SyncPlay — et ce qui ne part pas.

use serde_json::{Value, json};

use super::super::messages::WtClientMessage;
use super::adapter_tests::{T, command, joined, paths};
use super::wire::{CommandKind, GroupState, GroupUpdate, SyncPlayCall};

#[test]
fn my_ready_is_a_dated_report_and_lifts_my_wait() {
    let mut adapter = joined();
    let ready = WtClientMessage::Buffering {
        buffering: false,
        rtt_ms: Some(40.0),
        position_ticks: Some(6_000_000_000.0),
        barrier_id: Some(1.0),
    };
    let calls = adapter.translate(&ready, T + 1_250.0);
    assert_eq!(paths(&calls), ["/SyncPlay/Ready"]);
    assert_eq!(
        calls[0].body,
        json!({ "When": "2026-11-06T21:20:01.250Z", "PositionTicks": 6000000000_i64, "IsPlaying": false, "PlaylistItemId": "pl-1" })
    );
    assert!(adapter.room().unwrap().waiting_for_user_ids.is_empty());
    let loading = WtClientMessage::Buffering {
        buffering: true,
        rtt_ms: None,
        position_ticks: None,
        barrier_id: None,
    };
    assert_eq!(paths(&adapter.translate(&loading, T)), ["/SyncPlay/Buffering"]);
}

#[test]
fn a_play_during_a_wait_that_will_resume_is_not_sent() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    adapter.on_command(&command(CommandKind::Seek, T, 5.0), T);
    // Le groupe jouait : l'attente reprendra seule — un Unpause y forcerait le départ.
    assert!(
        adapter
            .translate(
                &WtClientMessage::Play {
                    position_ticks: 5.0,
                    force: None
                },
                T
            )
            .is_empty()
    );
    // En pause demandée pendant l'attente : la lecture redemandée part au serveur.
    adapter.on_group_update(
        &GroupUpdate::StateUpdate {
            state: GroupState::Waiting,
            reason: "Pause".into(),
        },
        T,
    );
    assert_eq!(
        paths(&adapter.translate(
            &WtClientMessage::Play {
                position_ticks: 5.0,
                force: None
            },
            T
        )),
        ["/SyncPlay/Unpause"]
    );
}

#[test]
fn what_syncplay_cannot_say_is_not_sent() {
    let mut adapter = joined();
    for message in [
        WtClientMessage::Chat { text: "salut".into() },
        WtClientMessage::Reaction { emoji: "🔥".into() },
        WtClientMessage::Typing { typing: true },
        WtClientMessage::AutonextDismiss,
        WtClientMessage::SkipIntroDismiss {
            segment_type: Some("Intro".into()),
        },
        WtClientMessage::SyncRequest,
        WtClientMessage::Goodbye,
        WtClientMessage::Tick {
            position_ticks: 1.0,
            paused: false,
            at_server_time: T,
            rtt_ms: None,
        },
    ] {
        assert!(adapter.translate(&message, T).is_empty(), "{message:?}");
    }
}

#[test]
fn the_rest_of_the_session_maps_to_syncplay_calls() {
    let mut adapter = joined();
    let body = |calls: Vec<SyncPlayCall>| -> (&'static str, Value) { (calls[0].path, calls[0].body.clone()) };
    let tick = WtClientMessage::Tick {
        position_ticks: 1.0,
        paused: false,
        at_server_time: T,
        rtt_ms: Some(37.5),
    };
    // Le ping annoncé est celui qui fait appliquer à Jellyfin (délai = 2 × ping) le délai du
    // serveur Tentacle : aller-retour + 100 ms, entre 180 et 900 ms.
    let ping = |rtt: f64| {
        let tick = WtClientMessage::Tick {
            position_ticks: 1.0,
            paused: false,
            at_server_time: T,
            rtt_ms: Some(rtt),
        };
        joined().translate(&tick, T)[0].body.clone()
    };
    assert_eq!(
        body(adapter.translate(&tick, T)),
        ("/SyncPlay/Ping", json!({ "Ping": 90 }))
    );
    assert_eq!(ping(260.0), json!({ "Ping": 180 }));
    assert_eq!(ping(2_000.0), json!({ "Ping": 450 }));
    let launch = WtClientMessage::SetItem {
        item_id: "b".into(),
        from_item_id: None,
        reason: "manual".into(),
        start_position_ticks: Some(420.0),
    };
    let calls = adapter.translate(&launch, T);
    // « Attendez-moi » d'abord : sans personne à attendre, Jellyfin lançait la lecture tout de suite.
    assert_eq!(paths(&calls), ["/SyncPlay/SetIgnoreWait", "/SyncPlay/SetNewQueue"]);
    assert_eq!(calls[0].body, json!({ "IgnoreWait": false }));
    assert_eq!(
        calls[1].body,
        json!({ "PlayingQueue": ["b"], "PlayingItemPosition": 0, "StartPositionTicks": 420 })
    );
    let leaving = WtClientMessage::Presence {
        in_playback: false,
        item_id: None,
        protocol_version: None,
        rtt_ms: None,
    };
    assert_eq!(
        body(adapter.translate(&leaving, T)),
        ("/SyncPlay/SetIgnoreWait", json!({ "IgnoreWait": true }))
    );
    let failed = WtClientMessage::PlaybackError { item_id: "item".into() };
    assert_eq!(
        body(adapter.translate(&failed, T)),
        ("/SyncPlay/SetIgnoreWait", json!({ "IgnoreWait": true }))
    );
}

#[test]
fn a_command_that_answers_my_own_request_is_recognised_as_mine() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    // La pause d'un autre : pas la mienne.
    assert!(
        !adapter
            .on_command(&command(CommandKind::Pause, T + 10.0, 1.0), T + 10.0)
            .unwrap()
            .own
    );
    adapter.on_command(&command(CommandKind::Unpause, T + 20.0, 1.0), T + 20.0);
    adapter.translate(&WtClientMessage::Pause { position_ticks: 2.0 }, T + 1_000.0);
    assert!(
        adapter
            .on_command(&command(CommandKind::Pause, T + 1_040.0, 2.0), T + 1_050.0)
            .unwrap()
            .own
    );
    // Soldée : la suivante n'est plus la mienne ; et une demande trop ancienne n'attend plus son écho.
    assert!(
        !adapter
            .on_command(&command(CommandKind::Pause, T + 1_100.0, 2.0), T + 1_100.0)
            .unwrap()
            .own
    );
    adapter.translate(
        &WtClientMessage::Seek {
            position_ticks: 9.0,
            seek_token: None,
        },
        T + 2_000.0,
    );
    assert!(
        !adapter
            .on_command(&command(CommandKind::Seek, T + 6_000.0, 9.0), T + 6_000.0)
            .unwrap()
            .own
    );
}

#[test]
fn a_stall_with_a_position_freezes_the_group_on_the_stalled_player() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    // Le lecteur cale en pleine lecture : il dit où geler la salle.
    let stall = WtClientMessage::Buffering {
        buffering: true,
        rtt_ms: Some(80.0),
        position_ticks: Some(8_561_021_688.0),
        barrier_id: None,
    };
    let calls = adapter.translate(&stall, T + 30_000.0);
    assert_eq!(
        (calls[0].path, &calls[0].body),
        ("/SyncPlay/Seek", &json!({ "PositionTicks": 8561021688_i64 }))
    );
    // Le serveur renvoie le seek à tous, moi compris : la salle m'attend, là où j'ai calé.
    let change = adapter
        .on_command(&command(CommandKind::Seek, T + 30_040.0, 8_561_021_688.0), T + 30_090.0)
        .unwrap();
    assert!(change.own && change.state.paused);
    assert_eq!(
        (change.state.position_ticks, change.state.waiting_for_user_ids.len()),
        (8_561_021_688.0, 1)
    );
    // Ce n'est pas un saut de l'utilisateur : aucun jeton de seek ne lui est rendu.
    assert_eq!(change.state.seek_token, None);
    // Pendant une attente déjà en cours, ou sans position (premier chargement) : un simple « je charge ».
    assert_eq!(paths(&adapter.translate(&stall, T + 30_100.0)), ["/SyncPlay/Buffering"]);
    let mut loading = joined();
    loading.on_command(&command(CommandKind::Unpause, T, 0.0), T);
    let first_load = WtClientMessage::Buffering {
        buffering: true,
        rtt_ms: None,
        position_ticks: None,
        barrier_id: None,
    };
    assert_eq!(paths(&loading.translate(&first_load, T)), ["/SyncPlay/Buffering"]);
}

#[test]
fn a_group_that_starts_waiting_is_no_longer_playing_even_without_a_command_for_me() {
    let mut adapter = joined();
    adapter.on_command(&command(CommandKind::Unpause, T, 6_000_000_000.0), T);
    // Un autre charge : Jellyfin n'envoie sa pause qu'aux appareils prêts. La salle se fige où elle en est.
    let waiting = GroupUpdate::StateUpdate {
        state: GroupState::Waiting,
        reason: "Buffer".into(),
    };
    let change = adapter.on_group_update(&waiting, T + 2_000.0).unwrap();
    assert_eq!(change.cause, "buffering");
    assert!(change.state.paused && change.state.pause_reason_is("buffering"));
    assert_eq!(
        (change.state.position_ticks, change.state.state_at_server_time),
        (6_020_000_000.0, T + 2_000.0)
    );
    // La commande datée, quand elle vient, dit la position exacte.
    let exact = adapter
        .on_command(&command(CommandKind::Pause, T + 1_990.0, 6_019_900_000.0), T + 2_010.0)
        .unwrap();
    assert_eq!(exact.state.position_ticks, 6_019_900_000.0);
}
