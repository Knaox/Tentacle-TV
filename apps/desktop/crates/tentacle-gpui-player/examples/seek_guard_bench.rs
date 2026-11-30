//! Banc SANS ÉCRAN de la garde d'après-saut (I-1) : le vrai mpv (`vo=null`, son nul cadencé), le
//! vrai fil d'évènements — donc la vraie garde (`video/mpv/seek_guard.rs`) —, un long fichier local.
//! Chaque tour : un saut exact (+30 s / −10 s), puis, la lecture repartie, le décodage est mis À LA
//! TRAÎNE pendant 1 s (`realtime=speed=0.3` : les images passent à 30 % de leur cadence) : l'image prend du retard sur le son, l'état qui fait COURIR
//! mpv pour rattraper. On relève ensuite, 3 s durant, l'écart (`avsync`) et l'allure de l'image.
//!
//! ```sh
//! TENTACLE_PLAYER_FILE=<long média> [TENTACLE_BENCH_NO_SEEK_GUARD=1] [TENTACLE_VIDEO_TRACE=<f>] \
//!   cargo run --profile fast -p tentacle-gpui-player --features bench --example seek_guard_bench
//! ```
use std::time::{Duration, Instant};

use tentacle_gpui_player::video::mpv::MpvCore;

const ROUNDS: u32 = 8;
/// Au-delà, la course se voit.
const VISIBLE_AV_S: f64 = 0.25;

fn number(core: &MpvCore, name: &str) -> Option<f64> {
    core.get_string(name)?.parse().ok()
}

fn wait_restart(core: &MpvCore) {
    let start = Instant::now();
    std::thread::sleep(Duration::from_millis(30));
    while core.get_string("seeking").as_deref() != Some("no") && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn main() {
    tentacle_gpui_player::hooks::allow_bench(true);
    let file = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : un long média local");
    let guard = std::env::var("TENTACLE_BENCH_NO_SEEK_GUARD").as_deref() != Ok("1");
    let (tx, _rx) = futures_channel::mpsc::unbounded();
    // Les options du lecteur, muettes (`ao=null`, cadencé), sortie vidéo nulle : aucun écran.
    let options = tentacle_gpui_player::video::init_options(true);
    let core = MpvCore::create(&options, &["time-pos"], 1, tx).expect("libmpv");
    core.command(0, &["loadfile", &file]);
    std::thread::sleep(Duration::from_secs(3));
    let duration = number(&core, "duration").unwrap_or(0.0);
    println!(
        "garde {} · {file} · {duration:.0} s",
        if guard { "ALLUMÉE" } else { "COUPÉE" }
    );
    let mut visible_total = Vec::new();
    for round in 0..ROUNDS {
        let position = number(&core, "time-pos").unwrap_or(0.0);
        let delta = if round % 3 == 2 { -10.0 } else { 30.0 };
        let mut target = (position + delta).max(0.0);
        if target > duration - 40.0 {
            target = 20.0;
        }
        core.command(0, &["seek", &format!("{target:.3}"), "absolute+exact"]);
        wait_restart(&core);
        core.command(0, &["vf", "add", "@lag:lavfi=[realtime=speed=0.3]"]);
        std::thread::sleep(Duration::from_millis(1000));
        core.command(0, &["vf", "remove", "@lag"]);
        // 3 s relevées toutes les 50 ms.
        let (mut peak, mut visible_ms) = (0.0f64, 0u32);
        let pos0 = number(&core, "time-pos").unwrap_or(0.0);
        let t0 = Instant::now();
        let mut fastest: f64 = 0.0;
        let mut last = (pos0, Instant::now());
        while t0.elapsed() < Duration::from_secs(3) {
            std::thread::sleep(Duration::from_millis(50));
            if core.get_string("seeking").as_deref() == Some("yes") {
                continue;
            }
            if let Some(av) = number(&core, "avsync") {
                peak = peak.max(av.abs());
                visible_ms += if av.abs() > VISIBLE_AV_S { 50 } else { 0 };
            }
            if let Some(pos) = number(&core, "time-pos") {
                let dt = last.1.elapsed().as_secs_f64();
                let dp = pos - last.0;
                if (0.0..2.0).contains(&dp) && dt > 0.04 {
                    // L'allure de l'image sur 250 ms glissantes : > 1,2, elle court.
                    if dt >= 0.25 {
                        fastest = fastest.max(dp / dt);
                        last = (pos, Instant::now());
                    }
                } else {
                    last = (pos, Instant::now());
                }
            }
        }
        println!(
            "tour {round} → {target:6.1} s : |avsync| max {peak:.3} s, écart visible {visible_ms:4} ms, allure max ×{fastest:.2}"
        );
        visible_total.push(visible_ms);
    }
    visible_total.sort_unstable();
    println!(
        "BILAN garde {} : écart visible médian {} ms, pire {} ms",
        if guard { "ALLUMÉE" } else { "COUPÉE" },
        visible_total[visible_total.len() / 2],
        visible_total.last().copied().unwrap_or(0)
    );
    std::process::exit(0);
}
