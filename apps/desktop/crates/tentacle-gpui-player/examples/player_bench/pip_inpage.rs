//! L'épreuve « PiP dans la page » (Linux, vidéo PEINTE par GPUI — X11, ou `TENTACLE_VIDEO_RENDER_API=1`) :
//! la vraie mire, le vrai `enter_pip`, la carte rendue par le calque de racine de l'app
//! (`pip/inpage.rs`). La carte reste ouverte `TENTACLE_PIP_HOLD_MS` (20 s) : le script du banc y
//! porte la main (xdotool) et capture l'écran ; puis « revenir au lecteur », et la vidéo reprend
//! toute la fenêtre.
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PipMode, PipRequest, PlayerNotice, StreamKind};
use tentacle_gpui_player::pip::PipLabels;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut App) {
    tentacle_gpui_player::pip::inpage::register(cx);
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

fn on<R>(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut BenchStage, &mut gpui::Window, &mut gpui::Context<BenchStage>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    on(handle, cx, |stage, _, cx| {
        let request = LoadRequest {
            url,
            kind: StreamKind::Local,
            title: "Banc".into(),
            ..Default::default()
        };
        stage.player.update(cx, |p, cx| p.load(request, cx));
    });
    pause(cx, 2500).await;
    let diag = |cx: &mut AsyncApp| on(handle, cx, |s, _, cx| s.player.read(cx).diagnostics());
    let state = |cx: &mut AsyncApp| on(handle, cx, |s, _, cx| s.player.read(cx).state().clone());
    let before = diag(cx);
    report.check("la lecture est lancée", state(cx).started, &before["frame"]);
    report.check(
        "la vidéo est peinte par GPUI",
        before["renderer"].is_object(),
        &before["renderer"],
    );
    let possible = on(handle, cx, |s, _, cx| s.player.read(cx).supports_pip());
    report.check("le PiP est possible", possible, possible);
    on(handle, cx, |s, _, cx| {
        let request = PipRequest {
            mode: PipMode::Docked,
            width: 480.0,
            height: 270.0,
        };
        let labels = PipLabels {
            title: "Banc · PiP dans la page".into(),
        };
        s.player.update(cx, |p, cx| p.enter_pip(request, &labels, cx));
    });
    pause(cx, 1500).await;
    let inside = diag(cx);
    report.check("la carte est ouverte", state(cx).pip_active, &inside["frame"]);
    report.fact("carte", &inside["frame"]);
    report.fact("sortie_de_mpv", &inside["pixels"]);
    println!("CARTE_OUVERTE");
    let hold = std::env::var("TENTACLE_PIP_HOLD_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    pause(cx, hold).await;
    let moved = diag(cx);
    report.fact("carte_apres_la_main", &moved["frame"]);
    report.fact("images", &moved["renderer"]);
    report.check(
        "la lecture continue dans la carte",
        !state(cx).paused || std::env::var("TENTACLE_PIP_PAUSED").is_ok(),
        state(cx).position_seconds.unwrap_or(0.0),
    );
    on(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.exit_pip(true, cx)));
    pause(cx, 1500).await;
    let back = diag(cx);
    let restored = on(handle, cx, |s, _, _| {
        s.notice_at(|n| matches!(n, PlayerNotice::PipClosed { restore: true }))
    });
    report.check(
        "revenir au lecteur ferme la carte",
        !state(cx).pip_active && restored.is_some(),
        &back["frame"],
    );
    println!("CARTE_FERMEE");
    pause(cx, 2500).await;
    on(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    pause(cx, 500).await;
}
