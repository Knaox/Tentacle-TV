//! L'épreuve « décodeur de l'aperçu » : ce que le cœur d'APERÇU (`preview_options()`, rendu en
//! mémoire puis peint par GPUI) prend pour décoder un média local, et ce que cela coûte — sans
//! compte ni serveur. L'épreuve `preview` (cadre, coins, défilement) relit l'image de la fenêtre,
//! ce que GPUI ne sait pas faire sous Linux ; celle-ci ne lit que mpv.
//!
//! `TENTACLE_PLAYER_FILE` : le média ; `TENTACLE_BENCH_PLAY_SECS` : la durée (8) ;
//! `TENTACLE_BENCH_SOFTWARE=1` : le décodage logiciel est attendu (H.264 avec le pilote NVIDIA) —
//! sinon le matériel est exigé ; `TENTACLE_BENCH_PREVIEW_OPTS="nom=valeur;…"` : des options posées
//! en direct sur le cœur né, AVANT l'ouverture (comparer deux réglages : `hwdec-codecs=…`,
//! `vd-lavc-threads=…`, `log-file=…`).
use gpui::{App, AsyncApp, WindowHandle};

use crate::preview_stage::PreviewBench;
use crate::report::{Memory, Report, cpu_seconds, pause};

pub fn start(handle: WindowHandle<PreviewBench>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

fn on<R>(
    handle: WindowHandle<PreviewBench>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut PreviewBench, &mut gpui::Window, &mut gpui::Context<PreviewBench>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

fn mpv(handle: WindowHandle<PreviewBench>, cx: &mut AsyncApp, name: &str) -> String {
    on(handle, cx, |b, _, cx| b.player.read(cx).mpv_property(name)).unwrap_or_default()
}

async fn run(handle: WindowHandle<PreviewBench>, cx: &mut AsyncApp, report: &mut Report) {
    let file = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    let seconds = std::env::var("TENTACLE_BENCH_PLAY_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(8);

    // Le cœur naît (rien ne joue) : sa mémoire à lui se compte à part de celle d'un aperçu.
    let before = Memory::now();
    on(handle, cx, |b, _, cx| b.player.update(cx, |p, cx| p.warm(cx)));
    pause(cx, 400).await;
    let warmed = Memory::now();
    report.fact("memoire_avant", format!("{before} ; cœur né : {warmed}"));
    for pair in std::env::var("TENTACLE_BENCH_PREVIEW_OPTS")
        .unwrap_or_default()
        .split(';')
    {
        if let Some((name, value)) = pair.split_once('=') {
            on(handle, cx, |b, _, cx| {
                b.player.read(cx).mpv_set(name.trim(), value.trim())
            });
        }
    }
    report.fact(
        "options",
        format!(
            "hwdec {} ; hwdec-codecs {} ; vd-lavc-threads {} ; vo {}",
            mpv(handle, cx, "hwdec"),
            mpv(handle, cx, "hwdec-codecs"),
            mpv(handle, cx, "vd-lavc-threads"),
            mpv(handle, cx, "vo"),
        ),
    );

    let ticket = on(handle, cx, |b, w, cx| b.ask(0, file, w, cx));
    let mut first = None;
    for _ in 0..500 {
        pause(cx, 10).await;
        first = on(handle, cx, |b, _, _| b.first_frame_at(ticket));
        if first.is_some() {
            break;
        }
    }
    report.check("première image de l'aperçu", first.is_some(), format!("{first:.0?} ms"));
    if first.is_none() {
        return;
    }
    let cpu = cpu_seconds();
    pause(cx, seconds * 1000).await;
    let used = cpu_seconds() - cpu;
    let playing = Memory::now();
    let hw = mpv(handle, cx, "hwdec-current");
    report.fact(
        "video",
        format!(
            "{} {}x{} ; hwdec-current {hw} ; images {} ({}) ; sautées {} (décodeur {})",
            mpv(handle, cx, "video-codec"),
            mpv(handle, cx, "width"),
            mpv(handle, cx, "height"),
            mpv(handle, cx, "video-params/pixelformat"),
            mpv(handle, cx, "video-params/hw-pixelformat"),
            mpv(handle, cx, "frame-drop-count"),
            mpv(handle, cx, "decoder-frame-drop-count"),
        ),
    );
    report.fact(
        "memoire_en_apercu",
        format!(
            "{playing} ; ajout depuis le cœur né : résidente {:+.0} Mio, pss {:+.0}, anonyme {:+.0}",
            playing.rss - warmed.rss,
            playing.pss - warmed.pss,
            playing.anon - warmed.anon,
        ),
    );
    report.fact(
        "processeur_en_apercu",
        format!("{:.0} % d'un cœur (tout le processus)", used / seconds as f64 * 100.0),
    );
    report.fact("carte", crate::gpu::usage());
    report.decoder(&hw);
    let stats = on(handle, cx, |b, _, cx| b.player.read(cx).stats());
    report.check(
        "l'aperçu joue : mpv rend, l'interface reçoit, GPUI peint",
        stats.rendered > 20 && stats.received > 20 && stats.painted > 20,
        format!("{stats:?}"),
    );
    on(handle, cx, |b, _, cx| {
        b.player.update(cx, |p, cx| p.release(ticket, cx))
    });
    pause(cx, 600).await;
    report.fact("memoire_aperçu_rendu", Memory::now());
}
