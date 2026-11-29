//! Les SCÉNARIOS du banc de précision : les deux clients (ceux du banc
//! TypeScript — mêmes horloges, mêmes réseaux, mêmes lecteurs), les scénarios
//! que les deux bancs partagent (mêmes graines, mêmes gestes), et une longue
//! séance où les horloges des appareils dérivent.

use super::super::engine::Precision;
use super::client::ClientSpec;
use super::net::NetSpec;
use super::player::PlayerSpec;
use super::world::{Gesture, Scenario};

pub fn client_a() -> ClientSpec {
    ClientSpec {
        user_id: "u1",
        clock_offset_ms: 1_250.0,
        clock_skew_ppm: 0.0,
        mount_at_ms: 100,
        net: NetSpec {
            base_ms: 12.0,
            jitter_ms: 25.0,
        },
        player: PlayerSpec {
            precision: Precision::Fine,
            load_ms: 900.0,
            play_latency_ms: 60.0,
            seek_latency_ms: 180.0,
            rate_skew: 0.0004,
            autoplay: false,
        },
    }
}

pub fn client_b() -> ClientSpec {
    ClientSpec {
        user_id: "u2",
        clock_offset_ms: -830.0,
        clock_skew_ppm: 0.0,
        mount_at_ms: 400,
        net: NetSpec {
            base_ms: 35.0,
            jitter_ms: 60.0,
        },
        player: PlayerSpec {
            precision: Precision::Fine,
            load_ms: 1_600.0,
            play_latency_ms: 110.0,
            seek_latency_ms: 320.0,
            rate_skew: -0.0003,
            autoplay: true,
        },
    }
}

/// Les scénarios du banc TypeScript que ce banc sait rejouer (mêmes graines, mêmes gestes).
pub fn shared_scenarios() -> Vec<(&'static str, Scenario)> {
    let steady = Scenario {
        seed: 11,
        duration_ms: 26_000,
        clients: [client_a(), client_b()],
        script: Vec::new(),
    };
    let gestures = Scenario {
        seed: 23,
        duration_ms: 40_000,
        clients: [client_a(), client_b()],
        script: vec![
            (6_000, 0, Gesture::Pause),
            (9_000, 1, Gesture::Play),
            (15_000, 0, Gesture::Seek(720.0)),
            (22_000, 1, Gesture::Seek(760.0)),
            (22_180, 1, Gesture::Seek(790.0)),
            (22_390, 1, Gesture::Seek(820.0)),
            (22_560, 1, Gesture::Seek(850.0)),
            (30_000, 1, Gesture::Stall(1_500.0)),
            (35_000, 0, Gesture::Pause),
            (35_400, 0, Gesture::Play),
        ],
    };
    let (mut fine_a, mut fine_b) = (client_a(), client_b());
    fine_a.player.rate_skew = 0.0;
    fine_b.player.rate_skew = 0.0;
    fine_b.player.autoplay = false;
    let glitches = Scenario {
        seed: 41,
        duration_ms: 40_000,
        clients: [fine_a, fine_b],
        script: vec![
            (9_000, 0, Gesture::Glitch(0.037)),
            (15_000, 0, Gesture::Glitch(-0.037)),
            (21_000, 0, Gesture::Glitch(0.041)),
            (27_000, 1, Gesture::Glitch(-0.041)),
            (33_000, 0, Gesture::Glitch(0.034)),
            (36_000, 1, Gesture::Glitch(0.046)),
        ],
    };
    vec![
        ("arrivée des deux lecteurs, reprise planifiée, régime établi", steady),
        (
            "gestes : pause, lecture demandée, seek, sauts rapides, lecteur qui cale",
            gestures,
        ),
        (
            "lecteurs fins : accrocs autour du seuil d'engagement de la dérive",
            glitches,
        ),
    ]
}

/// Une longue séance où les horloges des deux appareils dérivent en sens opposés.
pub fn drifting_clocks() -> Scenario {
    let (mut a, mut b) = (client_a(), client_b());
    a.clock_skew_ppm = 60.0;
    b.clock_skew_ppm = -45.0;
    Scenario {
        seed: 59,
        duration_ms: 120_000,
        clients: [a, b],
        script: Vec::new(),
    }
}
