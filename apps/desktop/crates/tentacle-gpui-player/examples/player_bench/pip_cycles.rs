//! L'épreuve « PiP », l'ENDURANCE (`TENTACLE_PIP_CYCLES=<n>`) : n fois « revenir au lecteur » puis
//! réduire de nouveau, sans pause de lecture — la fenêtre PiP naît et meurt pendant que mpv présente,
//! la couche change de fenêtre à chaque fois. Un plantage du pilote graphique s'y montre (le banc
//! meurt, son vidage dit le fil) ; une lecture rechargée ou perdue aussi. À jouer sur un média plus
//! long que l'épreuve (0,7 s par cycle).
use gpui::{AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{PipMode, PipRequest};
use tentacle_gpui_player::pip::{PipAction, PipLabels};

use crate::report::{Report, pause};
use crate::stage::BenchStage;

/// L'endurance n'est jouée que demandée (`TENTACLE_PIP_CYCLES=<n>`).
pub async fn run_if_asked(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, width: f64) {
    let asked = std::env::var("TENTACLE_PIP_CYCLES")
        .ok()
        .and_then(|s| s.parse::<u32>().ok());
    if let Some(cycles) = asked {
        run(handle, cx, report, cycles, width).await;
    }
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, cycles: u32, width: f64) {
    let load_id = |cx: &mut AsyncApp| {
        handle
            .update(cx, |s, _, cx| s.player.read(cx).state().load_id)
            .expect("fenêtre fermée")
    };
    let first = load_id(cx);
    for cycle in 1..=cycles {
        let _ = handle.update(cx, |s, _, cx| {
            s.player.update(cx, |p, cx| p.pip_press(PipAction::Restore, cx))
        });
        pause(cx, 350).await;
        let _ = handle.update(cx, |s, _, cx| {
            let request = PipRequest {
                mode: mode(),
                width,
                height: width * 270.0 / 480.0,
            };
            let labels = PipLabels {
                title: "Banc · PiP".into(),
            };
            s.player.update(cx, |p, cx| p.enter_pip(request, &labels, cx));
        });
        pause(cx, 350).await;
        eprintln!("[cycles] {cycle} / {cycles}");
    }
    let active = handle
        .update(cx, |s, _, cx| s.player.read(cx).state().pip_active)
        .expect("fenêtre fermée");
    report.check(
        "endurance : la même ouverture a tenu tous les allers-retours du PiP",
        active && load_id(cx) == first,
        format!("{cycles} cycles, pip_active {active}, load_id {}", load_id(cx)),
    );
}

/// `TENTACLE_PIP_MAIN_HOLD=<secondes>` : la lecture tenue dans la fenêtre PRINCIPALE (avant tout
/// PiP) pendant qu'une vraie souris la redimensionne — la vidéo doit suivre son cadre ; puis fin.
pub async fn main_hold_if_asked(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let Some(seconds) = std::env::var("TENTACLE_PIP_MAIN_HOLD")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
    else {
        return;
    };
    pause(cx, seconds * 1000).await;
    let diag = handle
        .update(cx, |s, _, cx| s.player.read(cx).diagnostics())
        .expect("fenêtre fermée");
    report.fact("tenu_principale", format!("{} px {}", diag["frame"], diag["pixels"]));
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    pause(cx, 800).await;
    report.finish();
}

/// Le mode demandé par le banc : ancré (le défaut d'une réduction, partout) ;
/// `TENTACLE_PIP_MODE=floating` : la fenêtre libre (Linux : la superposition dans un coin de l'écran).
pub fn mode() -> PipMode {
    match std::env::var("TENTACLE_PIP_MODE").as_deref() {
        Ok("floating") => PipMode::Floating,
        _ => PipMode::Docked,
    }
}
