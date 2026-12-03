//! L'épreuve « images justes » : ce que le lecteur MONTRE avec son décodeur d'office est-il l'image
//! que décode le logiciel ? Compter les images perdues ne suffit pas : le 3 déc. 2026, un H.264
//! décodé par Vulkan Video (pilote NVIDIA) rendait des images fausses sans en perdre une seule.
//!
//! Deux passes sur le même cœur, la même sortie, chacune lue DEPUIS LE DÉBUT sans aucun saut (un saut
//! exact n'atteint pas les images qui précèdent une image clé « ouverte » : il fausserait le témoin) :
//! 1. la lecture NORMALE (le décodeur que la liste du lecteur a pris) : toutes les `STEP` secondes,
//!    pause, relevé de l'instant exact de l'image montrée, capture en mémoire (`screenshot-raw`) ;
//! 2. le LOGICIEL (`hwdec=no`, posé en direct, le fichier rechargé) : la lecture s'arrête un peu
//!    avant chacun de ces instants, puis avance image par image jusqu'à lui ; capture.
//!
//! Chaque paire se compare pixel à pixel : un écart moyen de plus de `MEAN_LIMIT` (sur 255) ou plus
//! de `WRONG_LIMIT` des pixels au-delà de la tolérance, et l'image est FAUSSE. Avant de le dire, le
//! logiciel montre aussi ses images VOISINES (deux avant, deux après) : une pause peut figer l'image
//! d'avant celle que mpv annonce — une image juste mais décalée n'est pas une image fausse.
//!
//! `TENTACLE_PLAYER_FILE` : le média ; `TENTACLE_BENCH_PLAY_SECS` : la durée parcourue (12) ;
//! `TENTACLE_BENCH_STEP` : l'écart entre deux instants (1,0) ; `TENTACLE_BENCH_SHOT_DIR` : la pire
//! paire y est écrite en BGR0 brut (`pire-matériel-LxH.bgr0`, `pire-logiciel-LxH.bgr0`).
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PlayerNotice, StreamKind};
use tentacle_gpui_player::video::mpv::Shot;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

/// Au-delà, deux images du même instant ne sont plus la même image.
const MEAN_LIMIT: f64 = 3.0;
const WRONG_LIMIT: f64 = 0.01;
/// Une composante qui s'écarte de plus que cela (sur 255) fait un pixel faux.
const TOLERANCE: u8 = 40;

fn env_number(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn request() -> LoadRequest {
    let url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    let kind = if url.starts_with("http") {
        StreamKind::Progressive
    } else {
        StreamKind::Local
    };
    LoadRequest {
        url,
        kind,
        title: "Banc des images".into(),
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

fn read<R>(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut BenchStage, &mut gpui::Window, &mut gpui::Context<BenchStage>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

fn mpv(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &'static str) -> String {
    read(handle, cx, |s, _, cx| s.player.read(cx).mpv_property(name)).unwrap_or_default()
}

fn position(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> f64 {
    mpv(handle, cx, "time-pos").parse().unwrap_or(-1.0)
}

fn shot(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> Option<Shot> {
    read(handle, cx, |s, _, cx| s.player.read(cx).mpv_screenshot("video"))
}

fn is_wrong(distance: (f64, f64)) -> bool {
    distance.0 > MEAN_LIMIT || distance.1 > WRONG_LIMIT
}

/// L'image du matériel parmi les voisines de celle où le logiciel s'est posé (de −2 à +2 images) :
/// le plus petit écart trouvé.
async fn among_neighbours(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, hardware: &Shot) -> Option<(f64, f64)> {
    for _ in 0..2 {
        read(handle, cx, |s, _, cx| {
            s.player.read(cx).mpv_command(&["frame-back-step"])
        });
        pause(cx, 250).await;
    }
    let mut best: Option<(f64, f64)> = None;
    for _ in 0..5 {
        if let Some(found) = shot(handle, cx).and_then(|image| hardware.distance(&image, TOLERANCE))
            && best.is_none_or(|kept| found.0 < kept.0)
        {
            best = Some(found);
        }
        read(handle, cx, |s, _, cx| s.player.read(cx).mpv_command(&["frame-step"]));
        pause(cx, 250).await;
    }
    best
}

/// Attend qu'un avis du lecteur arrive (par pas de 20 ms, `tries` fois au plus).
async fn wait_for(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    tries: usize,
    wanted: fn(&PlayerNotice) -> bool,
) -> bool {
    for _ in 0..tries {
        if read(handle, cx, |s, _, _| s.notice_at(wanted)).is_some() {
            return true;
        }
        pause(cx, 20).await;
    }
    false
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let seconds = env_number("TENTACLE_BENCH_PLAY_SECS", 12.0);
    let step = env_number("TENTACLE_BENCH_STEP", 1.0).max(0.2);

    read(handle, cx, |stage, _, cx| {
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
    let started = wait_for(handle, cx, 500, |n| matches!(n, PlayerNotice::FirstFrame { .. })).await;
    report.check("première image", started, "");
    if !started {
        return;
    }
    let decoder = mpv(handle, cx, "hwdec-current");
    report.fact(
        "flux",
        format!(
            "{} ; hwdec-current {decoder} ; carte de la page : {}",
            mpv(handle, cx, "video-codec"),
            read(handle, cx, |_, window, _| window.gpu_specs()).map_or("?".to_owned(), |s| s.device_name)
        ),
    );

    // Passe 1 : la lecture normale, une capture par instant.
    let mut taken: Vec<(f64, Shot)> = Vec::new();
    let mut target = step;
    while target <= seconds {
        let mut waited = 0;
        while position(handle, cx) < target && waited < 400 {
            pause(cx, 20).await;
            waited += 1;
        }
        read(handle, cx, |s, _, cx| s.player.read(cx).pause());
        pause(cx, 300).await;
        let at = position(handle, cx);
        if let Some(image) = shot(handle, cx) {
            taken.push((at, image));
        }
        read(handle, cx, |s, _, cx| s.player.read(cx).play());
        target += step;
    }
    let dropped = mpv(handle, cx, "frame-drop-count");
    report.check(
        "des images ont été relevées pendant la lecture",
        taken.len() >= 3,
        format!("{} instants ; images perdues : {dropped}", taken.len()),
    );
    if decoder == "no" || decoder.is_empty() {
        report.fact("verdict", "décodage LOGICIEL d'office pour ce flux : rien à comparer");
        read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
        pause(cx, 1500).await;
        return;
    }

    // Passe 2 : le logiciel, le même fichier relu depuis le début.
    read(handle, cx, |stage, _, cx| {
        stage.notices.clear();
        stage.player.read(cx).mpv_set("hwdec", "no");
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
    wait_for(handle, cx, 500, |n| matches!(n, PlayerNotice::FirstFrame { .. })).await;
    let software = mpv(handle, cx, "hwdec-current");
    report.check("la seconde passe décode en logiciel", software == "no", &software);

    let (mut wrong_frames, mut compared) = (0, 0);
    let mut worst: Option<(f64, usize, Shot)> = None;
    for (index, (at, hardware)) in taken.iter().enumerate() {
        // Jusqu'à un tiers de seconde avant l'instant en lecture, puis image par image.
        let mut waited = 0;
        while position(handle, cx) < at - 0.35 && waited < 600 {
            pause(cx, 10).await;
            waited += 1;
        }
        read(handle, cx, |s, _, cx| s.player.read(cx).pause());
        pause(cx, 250).await;
        for _ in 0..40 {
            let before = position(handle, cx);
            if before >= at - 0.002 {
                break;
            }
            read(handle, cx, |s, _, cx| s.player.read(cx).mpv_command(&["frame-step"]));
            for _ in 0..40 {
                pause(cx, 15).await;
                if position(handle, cx) != before {
                    break;
                }
            }
        }
        pause(cx, 120).await;
        let landed = position(handle, cx);
        let Some(reference) = shot(handle, cx) else { continue };
        let Some(mut distance) = hardware.distance(&reference, TOLERANCE) else {
            report.check(&format!("t = {at:.3} s : même taille"), false, "tailles différentes");
            continue;
        };
        let mut note = "";
        if is_wrong(distance)
            && let Some(nearest) = among_neighbours(handle, cx, hardware).await
            && !is_wrong(nearest)
        {
            (distance, note) = (nearest, "  (image voisine : décalage d'une image, pas une faute)");
        }
        let (mean, wrong) = distance;
        compared += 1;
        let bad = is_wrong(distance);
        wrong_frames += usize::from(bad);
        println!(
            "fait   t = {at:>7.3} s (logiciel à {landed:.3}) : écart moyen {mean:>6.2} ; pixels faux {:>5.1} %{}{note}",
            wrong * 100.0,
            if bad { "  ← FAUSSE" } else { "" }
        );
        if worst.as_ref().is_none_or(|(w, _, _)| mean > *w) {
            worst = Some((mean, index, reference));
        }
        read(handle, cx, |s, _, cx| s.player.read(cx).play());
    }
    if let (Some(dir), Some((_, index, reference))) = (std::env::var_os("TENTACLE_BENCH_SHOT_DIR"), &worst) {
        let dir = std::path::PathBuf::from(dir);
        let (w, h) = (reference.width, reference.height);
        for (name, image) in [("matériel", &taken[*index].1), ("logiciel", reference)] {
            let mut tight = Vec::with_capacity(w * h * 4);
            for row in 0..h {
                tight.extend_from_slice(&image.data[row * image.stride..row * image.stride + w * 4]);
            }
            let _ = std::fs::write(dir.join(format!("pire-{name}-{w}x{h}.bgr0")), tight);
        }
    }
    report.check(
        &format!("les images montrées par « {decoder} » sont celles du logiciel"),
        compared >= 3 && wrong_frames == 0,
        format!("{wrong_frames} fausse(s) sur {compared} instants comparés"),
    );
    read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    pause(cx, 1500).await;
}
