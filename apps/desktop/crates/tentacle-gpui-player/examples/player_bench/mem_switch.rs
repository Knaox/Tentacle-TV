//! L'épreuve « changement de flux » : ce que pèse un flux ouvert À LA SUITE d'un autre dans le MÊME
//! lecteur — le geste du menu Qualité (la lecture directe d'abord, puis le palier transcodé : le
//! cœur de mpv ne renaît pas, `loadfile replace`). Le flux d'arrivée ne doit pas peser plus que
//! joué SEUL : ce que le premier a libéré (sa réserve, ses images, ses tables) ne reste pas dans
//! les tas du processus.
//!
//! `TENTACLE_PLAYER_FILE` : le premier flux ; `TENTACLE_BENCH_SWITCH_FILE` : le second, ouvert à
//! la position atteinte ; `TENTACLE_BENCH_PLAY_SECS` : la durée de chaque phase (40) ;
//! `TENTACLE_BENCH_SWITCHES` : le nombre de changements, en alternant les deux flux (1 ; impair :
//! on finit sur le second) — dans l'app, chaque changement de qualité laissait 20 à 40 Mo derrière lui ;
//! `TENTACLE_BENCH_MAX_CARRIED_MIB` : ce que le second a le droit de garder du premier, en mémoire
//! anonyme, contre sa propre lecture seule (30).
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PlayerNotice, StreamKind};

use crate::mem::{breathe, env_number, mpv, read, reserve};
use crate::report::{Memory, Report, pause};
use crate::stage::BenchStage;

fn request(url: String, start_seconds: f64) -> LoadRequest {
    let kind = if url.contains(".m3u8") {
        StreamKind::Hls
    } else if url.starts_with("http") {
        StreamKind::Progressive
    } else {
        StreamKind::Local
    };
    LoadRequest {
        url,
        kind,
        start_seconds,
        title: "Banc changement de flux".into(),
        ..Default::default()
    }
}

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

/// Ouvre `url` (à la suite du flux en cours s'il y en a un) et attend sa première image.
async fn open(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, url: String, at: f64) -> Option<f64> {
    read(handle, cx, |stage, _, cx| {
        stage.notices.clear();
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(url, at), cx));
    });
    for _ in 0..400 {
        pause(cx, 50).await;
        let first = read(handle, cx, |s, _, _| {
            s.notice_at(|n| matches!(n, PlayerNotice::FirstFrame { .. }))
        });
        let failed = read(handle, cx, |s, _, _| {
            s.notice_at(|n| matches!(n, PlayerNotice::Failed { .. }))
        });
        if first.is_some() || failed.is_some() {
            return first;
        }
    }
    None
}

/// Une phase de lecture : un relevé toutes les 5 s ; rend le dernier (le régime établi).
async fn play(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &str, seconds: u64) -> Memory {
    let mut last = Memory::now();
    for tick in 1..=seconds / 5 {
        breathe(handle, cx, 5000).await;
        last = Memory::now();
        let (mib, ahead) = reserve(handle, cx);
        println!(
            "fait   {name} t={:>3}s : {last} ; réserve {mib:.0} Mio / {ahead:.0} s ; {} ; position {} s",
            tick * 5,
            mpv(handle, cx, "video-codec").split(' ').next().unwrap_or("?"),
            mpv(handle, cx, "time-pos").split('.').next().unwrap_or("?"),
        );
    }
    last
}

async fn stop(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> Memory {
    read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    breathe(handle, cx, 6000).await;
    Memory::now()
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let first_url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le premier flux");
    let second_url = std::env::var("TENTACLE_BENCH_SWITCH_FILE").expect("TENTACLE_BENCH_SWITCH_FILE : le second flux");
    let seconds = env_number("TENTACLE_BENCH_PLAY_SECS", 40.0) as u64;
    let allowed = env_number("TENTACLE_BENCH_MAX_CARRIED_MIB", 30.0);
    // Impair : l'épreuve finit sur le second flux, celui qu'elle rejoue seul.
    let switches = (env_number("TENTACLE_BENCH_SWITCHES", 1.0) as usize).max(1) | 1;

    breathe(handle, cx, 2000).await;
    report.fact("memoire_avant", Memory::now());

    // Le premier flux (la lecture directe), puis le second À SA SUITE, dans le même cœur.
    let first = open(handle, cx, first_url.clone(), 0.0).await;
    report.check(
        "premier flux : première image",
        first.is_some(),
        format!("{first:.0?} ms"),
    );
    if first.is_none() {
        return;
    }
    let direct = play(handle, cx, "premier flux", seconds).await;
    // Les changements : le second flux, puis le premier, puis le second… — chacun à la position
    // atteinte, dans le même cœur. Le dernier ouvert est toujours le SECOND (un nombre impair).
    let mut after = direct;
    let mut position = 0.0;
    for change in 1..=switches {
        position = mpv(handle, cx, "time-pos").parse().unwrap_or(position);
        let (name, url) = if change % 2 == 1 {
            ("second flux, à la suite", second_url.clone())
        } else {
            ("premier flux, de retour", first_url.clone())
        };
        let switched = open(handle, cx, url, position).await;
        report.check(
            &format!("changement {change} : première image"),
            switched.is_some(),
            format!("{switched:.0?} ms"),
        );
        if switched.is_none() {
            return;
        }
        after = play(handle, cx, name, seconds).await;
    }
    report.fact("arrêt", stop(handle, cx).await);

    // Le second flux SEUL (un cœur neuf), à la même position : la référence.
    let alone = open(handle, cx, second_url, position).await;
    report.check(
        "second flux seul : première image",
        alone.is_some(),
        format!("{alone:.0?} ms"),
    );
    if alone.is_none() {
        return;
    }
    let reference = play(handle, cx, "second flux, seul", seconds).await;
    report.fact("arrêt final", stop(handle, cx).await);

    let carried = (after.anon + after.swap) - (reference.anon + reference.swap);
    report.check(
        &format!("le flux ouvert à la suite ne garde pas plus de {allowed:.0} Mio du premier"),
        carried <= allowed,
        format!(
            "anonyme {carried:+.0} Mio contre sa lecture seule (résidente {:+.0}) ; premier flux {direct}",
            after.rss - reference.rss
        ),
    );
}
