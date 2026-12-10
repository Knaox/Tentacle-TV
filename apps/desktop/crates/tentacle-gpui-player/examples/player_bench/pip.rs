//! L'épreuve « PiP » : la couche vidéo est PRÊTÉE à la fenêtre native puis rendue, sans que mpv le
//! sache — même ouverture, lecture continue, HDR gardé. En banc la fenêtre PiP est ANCRÉE au coin de
//! la fenêtre principale (hors écran) : rien ne paraît devant ; l'image à l'écran se voit sans banc.
//! Linux : la fenêtre PiP est une carte dans la fenêtre du banc (à jouer dans un KWin virtuel) ;
//! sa TAILLE s'y éprouve (`pip_resize.rs` : molette, bords tirés, bornes, largeur
//! retenue), et l'ENTRÉE en PiP s'y mesure (appel, première image à la taille du PiP, gel du fil
//! de l'interface).
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PipRequest, PlayerNotice, StreamKind};
use tentacle_gpui_player::pip::PipLabels;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

#[path = "pip_cycles.rs"]
mod cycles;
#[cfg(target_os = "macos")]
#[path = "pip_mac.rs"]
mod mac;
#[cfg(target_os = "linux")]
#[path = "pip_place.rs"]
mod place;
#[cfg(target_os = "linux")]
#[path = "pip_place_more.rs"]
mod place_more;
#[cfg(target_os = "linux")]
#[path = "pip_resize.rs"]
mod resize;
#[cfg(windows)]
#[path = "pip_win.rs"]
mod win;

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut App) {
    #[cfg(target_os = "linux")]
    let stored = place::install_store(cx);
    #[cfg(not(target_os = "linux"))]
    let stored = false;
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report, stored).await;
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

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, stored: bool) {
    let _ = stored;
    let url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    #[cfg(target_os = "linux")]
    resize::prepare(handle, cx).await;
    on(handle, cx, |stage, _, cx| {
        stage.loaded_at = Some(std::time::Instant::now());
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
    let (before, load_id) = (diag(cx), state(cx).load_id);
    report.check(
        "la lecture est lancée dans la fenêtre principale",
        state(cx).started,
        &before["frame"],
    );

    cycles::main_hold_if_asked(handle, cx, report).await;
    // Réduire : la couche passe dans la fenêtre PiP, à la largeur RETENUE (sinon 480), comme la
    // scène de l'app (`stage/pip.rs`). L'entrée se mesure : l'appel, la première image rendue à la
    // taille du PiP, et le plus long gel du fil de l'interface pendant ce temps.
    let width = cx
        .update(|cx| tentacle_gpui_player::pip::remembered::width(cx))
        .unwrap_or(480.0);
    // Linux : le lecteur connaît la fenêtre du banc et ses changements, comme dans l'app.
    #[cfg(target_os = "linux")]
    place::watch_home(handle, cx);
    // macOS : la fenêtre du banc à l'écran, derrière les autres — la fenêtre PiP y est posée.
    #[cfg(target_os = "macos")]
    mac::prepare(handle, cx);
    let stalls = crate::stall::start(handle, cx);
    pause(cx, 400).await;
    let idle = crate::stall::take_worst_ms(&stalls);
    #[cfg(windows)]
    let measure = win::begin(); // Windows : l'écran et la trace pendant l'entrée (`pip_win.rs`)
    let asked = std::time::Instant::now();
    on(handle, cx, |s, _, cx| {
        let request = PipRequest {
            mode: cycles::mode(),
            width,
            height: width * 270.0 / 480.0,
        };
        let labels = PipLabels {
            title: "Banc · PiP".into(),
        };
        s.player.update(cx, |p, cx| p.enter_pip(request, &labels, cx));
    });
    let call_ms = asked.elapsed().as_secs_f64() * 1000.0;
    let mut first_ms = None;
    while first_ms.is_none() && asked.elapsed().as_millis() < 1500 {
        pause(cx, 4).await;
        let osd = on(handle, cx, |s, _, cx| {
            s.player.read(cx).mpv_property("osd-dimensions/w")
        });
        if osd.and_then(|w| w.parse::<f64>().ok()).is_some_and(|w| w < 1200.0) {
            first_ms = Some(asked.elapsed().as_secs_f64() * 1000.0);
        }
    }
    pause(cx, 1500_u64.saturating_sub(asked.elapsed().as_millis() as u64)).await;
    let stall_ms = crate::stall::take_worst_ms(&stalls);
    #[cfg(windows)]
    win::end("mesure_entree", measure, report);
    report.fact(
        "entree_en_pip",
        format!(
            "appel {call_ms:.1} ms, première image à la taille du PiP {:.0} ms, gel du fil de l'interface {stall_ms:.0} ms (au repos {idle:.0} ms)",
            first_ms.unwrap_or(-1.0)
        ),
    );
    if let Ok(limit) = std::env::var("TENTACLE_PIP_STALL_MS").map(|v| v.parse::<f64>().unwrap_or(0.0)) {
        report.check(
            "l'entrée en PiP ne gèle pas l'interface",
            stall_ms <= limit && first_ms.is_some(),
            format!("{stall_ms:.0} ms (plafond {limit:.0})"),
        );
    }
    let (inside, st) = (diag(cx), state(cx));
    let pip = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame());
    report.fact("fenetre_pip (x, y, largeur, hauteur)", format!("{pip:?}"));
    // La couche occupe la fenêtre moins son cadre (ombre + liseré) ; Windows : `pip_win.rs`.
    #[cfg(windows)]
    let (w, h) = pip.map_or((0.0, 0.0), |f| (f.2, f.3)); // posée à l'échelle : `pip_win_hand.rs`
    #[cfg(not(windows))]
    let (w, h) = (
        inside["frame"][2].as_f64().unwrap_or(0.0),
        inside["frame"][3].as_f64().unwrap_or(0.0),
    );
    let inset = 2.0 * tentacle_gpui_player::pip::geometry::PipFrame::of_platform().inset();
    report.check(
        "la couche remplit la fenêtre PiP, cadre ôté, à la largeur demandée",
        pip.is_some_and(|f| (f.2 - inset - w).abs() < 1.0 && (f.3 - inset - h).abs() < 1.0) && w == width,
        format!("couche {w} × {h}, fenêtre {pip:?}, demandée {width}"),
    );
    let osd = on(handle, cx, |s, _, cx| {
        s.player.read(cx).mpv_property("osd-dimensions/w")
    })
    .unwrap_or_default();
    report.check(
        "mpv rend à la taille du PiP",
        osd.parse::<f64>().ok() == inside["pixels"][0].as_f64(),
        format!("osd-dimensions/w {osd}, pixels {}", inside["pixels"]),
    );
    report.check("le lecteur se dit en PiP", st.pip_active, "pip_active");
    report.check(
        "même ouverture : mpv n'a rien rechargé",
        st.load_id == load_id,
        format!("load_id {}", st.load_id),
    );
    report.check(
        "la couleur de la couche est gardée (HDR compris)",
        inside["layer"] == before["layer"] && inside["hdr"] == before["hdr"],
        format!("{} / {}", inside["hdr"], inside["layer"]),
    );
    // La sortie de mpv pendant le PiP (une source HDR : `pq / bt.2020` — la couche a changé de
    // fenêtre et de taille, pas de couleur).
    let target = |cx: &mut AsyncApp| {
        on(handle, cx, |s, _, cx| {
            let player = s.player.read(cx);
            let of = |name: &str| player.mpv_property(name).unwrap_or_default();
            format!(
                "{} / {}",
                of("video-target-params/gamma"),
                of("video-target-params/primaries")
            )
        })
    };
    report.fact("sortie_en_pip (gamma / primaires)", target(cx));
    let p1 = state(cx).position_seconds.unwrap_or(0.0);
    pause(cx, 1200).await;
    let p2 = state(cx).position_seconds.unwrap_or(0.0);
    report.check(
        "la lecture continue pendant le PiP",
        p2 > p1 + 0.8,
        format!("{p1:.2} → {p2:.2} s"),
    );

    #[cfg(windows)]
    win::wheel(handle, cx, report).await;

    // `TENTACLE_PIP_CYCLES=<n>` : l'endurance des allers-retours du PiP (`pip_cycles.rs`).
    cycles::run_if_asked(handle, cx, report, width).await;

    // `TENTACLE_PIP_HOLD=<secondes>` : la fenêtre PiP reste ouverte, son cadre relevé à chaque
    // changement, pendant qu'une VRAIE souris agit (celle, factice, d'un KWin virtuel) ; puis fin.
    if let Some(seconds) = std::env::var("TENTACLE_PIP_HOLD")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
    {
        let (held, mut last) = (std::time::Instant::now(), None);
        while held.elapsed().as_secs() < seconds {
            let frame = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame());
            if frame != last {
                last = frame;
                report.fact("tenu", format!("{:>5} ms {frame:?}", held.elapsed().as_millis()));
            }
            pause(cx, 16).await;
        }
        report.fact("tenu_fin", format!("{:?} px {}", diag(cx)["frame"], diag(cx)["pixels"]));
        on(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
        return pause(cx, 800).await;
    }

    // macOS : ANCRÉE dans la fenêtre, la suit, se porte et se tire ; détachée, se tire (`pip_mac.rs`).
    #[cfg(target_os = "macos")]
    mac::run(handle, cx, report).await;
    // Linux : la TAILLE (molette, bords tirés, bornes, largeur retenue) — `pip_resize.rs`.
    #[cfg(target_os = "linux")]
    resize::run(handle, cx, report, stored).await;
    report.fact("sortie_apres_les_tirages (gamma / primaires)", target(cx));
    let w = diag(cx)["frame"][2].as_f64().unwrap_or(w);

    // Linux : la PLACE — la carte se pose où la main la lâche, ne sort jamais de la fenêtre et
    // suit le bord qu'elle tient (`pip_place.rs`, `pip_place_more.rs`).
    #[cfg(target_os = "linux")]
    place::run(handle, cx, report, load_id).await;
    let _ = w;
    // Le bouton « pause » du PiP (son canal) : la lecture s'arrête, puis reprend.
    on(handle, cx, |s, _, cx| {
        s.player.update(cx, |p, cx| {
            p.pip_press(tentacle_gpui_player::pip::PipAction::TogglePlay, cx)
        })
    });
    pause(cx, 500).await;
    report.check("le bouton pause du PiP met en pause", state(cx).paused, "paused");
    // La fenêtre PiP en pause : ses commandes posées (fondu de 200 ms), rendue hors écran.
    pause(cx, 400).await;
    if let Ok(path) = std::env::var("TENTACLE_PIP_SHOT") {
        let saved = on(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.pip_render(cx)))
            .map(|image| image.save(&path).is_ok());
        report.check("la fenêtre PiP se rend (commandes en pause)", saved == Some(true), path);
    }
    on(handle, cx, |s, _, cx| {
        s.player.update(cx, |p, cx| {
            p.pip_press(tentacle_gpui_player::pip::PipAction::TogglePlay, cx)
        })
    });
    pause(cx, 300).await;

    // « Agrandir » : la couche revient à sa place, la fenêtre PiP se ferme, l'avis part.
    #[cfg(windows)]
    let measure = win::begin();
    on(handle, cx, |s, _, cx| {
        s.notices.clear();
        s.player.update(cx, |p, cx| {
            p.pip_press(tentacle_gpui_player::pip::PipAction::Restore, cx)
        });
    });
    pause(cx, 800).await;
    #[cfg(windows)]
    win::end("mesure_retour", measure, report);
    let (after, st) = (diag(cx), state(cx));
    let closed = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame().is_none());
    let restored = on(handle, cx, |s, _, _| {
        s.notice_at(|n| matches!(n, PlayerNotice::PipClosed { restore: true }))
            .is_some()
    });
    report.check(
        "retour : la couche reprend son cadre dans la fenêtre principale",
        after["frame"] == before["frame"] && after["pixels"] == before["pixels"],
        format!("{} px {}", after["frame"], after["pixels"]),
    );
    report.check(
        "retour : fenêtre PiP fermée, avis « revenir au lecteur »",
        closed && restored && !st.pip_active,
        "PipClosed { restore: true }",
    );
    report.check(
        "toujours la même ouverture, la lecture continue",
        st.load_id == load_id && !st.paused && st.position_seconds.unwrap_or(0.0) > p2,
        format!("{:?} s", st.position_seconds),
    );
    report.check(
        "HDR gardé au retour",
        after["layer"] == before["layer"] && after["hdr"] == before["hdr"],
        format!("{} / {}", after["hdr"], after["layer"]),
    );
    // La lecture s'arrête avant la sortie (comme l'épreuve play) : sortir avec une sortie vidéo
    // vivante fait planter les destructeurs du pilote NVIDIA (l'app, elle, sort par `_exit`).
    on(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    pause(cx, 800).await;
}
