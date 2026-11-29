//! Le lecteur vu à travers la porte : extrapolation, effet immédiat de ses propres ordres,
//! instantanés périmés.

use super::super::engine::{PlayerPort, Precision};
use super::snapshot::{PlayerCommand, PlayerSnapshot, SnapshotPlayer};

fn snapshot(position_seconds: f64, paused: bool, at_ms: f64) -> PlayerSnapshot {
    PlayerSnapshot {
        position_seconds,
        paused,
        media_ready: Some(true),
        seeking: Some(false),
        buffering: None,
        rate: None,
        at_ms,
    }
}

#[test]
fn a_playing_snapshot_is_extrapolated_to_the_instant_of_the_step() {
    let mut player = SnapshotPlayer::new(Precision::Fine);
    assert!(player.apply(&snapshot(600.0, false, 10_000.0)));
    player.begin(10_250.0);
    assert_eq!(player.position_seconds(), 600.25);
    // À vitesse 1,05, le quart de seconde compte pour 262,5 ms.
    player.set_rate(1.05);
    player.begin(10_500.0);
    assert_eq!(player.position_seconds(), 600.25 + 0.25 * 1.05);
    // En pause, en chargement ou pendant un saut : la position ne bouge pas.
    assert!(player.apply(&snapshot(700.0, true, 11_000.0)));
    player.begin(12_000.0);
    assert_eq!(player.position_seconds(), 700.0);
    let loading = PlayerSnapshot {
        media_ready: Some(false),
        ..snapshot(700.0, false, 12_000.0)
    };
    assert!(player.apply(&loading));
    player.begin(13_000.0);
    assert_eq!(player.position_seconds(), 700.0);
    // Un instantané trop vieux ne porte plus : cinq secondes au plus (ici à la vitesse que le
    // client redit : 1 — sans elle, celle du dernier ordre resterait).
    let back_to_normal = PlayerSnapshot {
        rate: Some(1.0),
        ..snapshot(100.0, false, 13_000.0)
    };
    assert!(player.apply(&back_to_normal));
    player.begin(60_000.0);
    assert_eq!(player.position_seconds(), 105.0);
}

#[test]
fn its_own_orders_take_effect_at_once_and_leave_the_step() {
    let mut player = SnapshotPlayer::new(Precision::Coarse);
    player.apply(&snapshot(600.0, false, 10_000.0));
    player.begin(10_100.0);
    player.pause();
    assert!(player.is_paused());
    assert_eq!(player.position_seconds(), 600.1);
    player.begin(10_400.0);
    assert_eq!(player.position_seconds(), 600.1, "en pause : figé où l'ordre l'a pris");
    player.seek_to(42.0);
    assert_eq!(player.position_seconds(), 42.0);
    assert_eq!(player.is_seeking(), Some(true));
    player.play();
    assert!(!player.is_paused());
    player.begin(10_900.0);
    assert_eq!(
        player.position_seconds(),
        42.0,
        "il n'avance pas avant que le client dise qu'il est parti"
    );
    player.prime_gesture();
    player.cancel_auto_next();
    assert_eq!(
        player.take_commands(),
        [
            PlayerCommand::Pause,
            PlayerCommand::SeekTo { seconds: 42.0 },
            PlayerCommand::Play,
            PlayerCommand::PrimeGesture,
            PlayerCommand::CancelAutoNext
        ]
    );
    assert!(player.take_commands().is_empty());
    assert_eq!(player.precision(), Precision::Coarse);
}

#[test]
fn a_snapshot_taken_before_the_last_order_is_dropped() {
    let mut player = SnapshotPlayer::new(Precision::Fine);
    player.apply(&snapshot(600.0, false, 10_000.0));
    player.begin(10_100.0);
    player.pause();
    // Relevé 20 ms AVANT la pause, arrivé après : le lecteur n'avait pas encore obéi.
    assert!(!player.apply(&snapshot(600.08, false, 10_080.0)));
    assert!(player.is_paused());
    // Relevé après : c'est lui qui fait foi.
    assert!(player.apply(&snapshot(600.11, true, 10_130.0)));
    assert_eq!(player.position_seconds(), 600.11);
    // Un changement de vitesse, lui, ne périme rien : un instantané relevé juste avant reste bon.
    player.begin(10_300.0);
    player.set_rate(1.02);
    assert!(player.apply(&snapshot(600.2, false, 10_250.0)));
    // Une position illisible n'est pas crue.
    assert!(!player.apply(&snapshot(f64::NAN, true, 10_200.0)));
}

#[test]
fn a_player_starved_of_data_does_not_move() {
    let mut player = SnapshotPlayer::new(Precision::Coarse);
    // En lecture mais le cache est vide : la position reste où elle est, quel que soit le temps passé.
    let starved = PlayerSnapshot {
        buffering: Some(true),
        ..snapshot(300.0, false, 10_000.0)
    };
    assert!(player.apply(&starved));
    player.begin(12_000.0);
    assert_eq!(player.position_seconds(), 300.0);
    // Les données reviennent : il avance de nouveau, depuis l'heure de CETTE mesure.
    let fed = PlayerSnapshot {
        buffering: Some(false),
        ..snapshot(300.0, false, 12_000.0)
    };
    assert!(player.apply(&fed));
    player.begin(12_500.0);
    assert_eq!(player.position_seconds(), 300.5);
}
