//! L'épreuve « PiP » : la couche vidéo est PRÊTÉE à la fenêtre native puis rendue, sans que mpv le
//! sache — même ouverture, lecture continue, HDR gardé. En banc la fenêtre PiP est ANCRÉE au coin de
//! la fenêtre principale (hors écran) : rien ne paraît devant ; l'image à l'écran se voit sans banc.
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PipMode, PipRequest, PlayerNotice, StreamKind};
use tentacle_gpui_player::pip::PipLabels;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut App) {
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

    // Réduire : la couche passe dans la fenêtre PiP, à sa taille.
    on(handle, cx, |s, _, cx| {
        let request = PipRequest {
            mode: PipMode::Docked,
            width: 480.0,
            height: 270.0,
        };
        let labels = PipLabels {
            title: "Banc · PiP".into(),
        };
        s.player.update(cx, |p, cx| p.enter_pip(request, &labels, cx));
    });
    pause(cx, 1500).await;
    let (inside, st) = (diag(cx), state(cx));
    let pip = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame());
    report.fact("fenetre_pip (x, y, largeur, hauteur)", format!("{pip:?}"));
    let (w, h) = (
        inside["frame"][2].as_f64().unwrap_or(0.0),
        inside["frame"][3].as_f64().unwrap_or(0.0),
    );
    // La couche occupe la fenêtre moins son cadre (ombre + liseré, de chaque côté).
    let inset = 2.0 * tentacle_gpui_player::pip::geometry::PipFrame::of_platform().inset();
    report.check(
        "la couche remplit la fenêtre PiP, cadre ôté",
        pip.is_some_and(|f| (f.2 - inset - w).abs() < 1.0 && (f.3 - inset - h).abs() < 1.0) && w < 700.0,
        format!("couche {w} × {h}, fenêtre {pip:?}"),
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
    let p1 = state(cx).position_seconds.unwrap_or(0.0);
    pause(cx, 1200).await;
    let p2 = state(cx).position_seconds.unwrap_or(0.0);
    report.check(
        "la lecture continue pendant le PiP",
        p2 > p1 + 0.8,
        format!("{p1:.2} → {p2:.2} s"),
    );

    // Linux : un glisser franc vers le coin opposé — la fenêtre (en superposition, immobile) est
    // ROUVERTE en haut à gauche ; la vidéo la suit, la lecture continue, rien n'est rechargé.
    if cfg!(target_os = "linux") {
        let before_drag = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame());
        on(handle, cx, |s, _, cx| {
            s.player.update(cx, |p, cx| p.pip_drag(-4000.0, -3000.0, cx))
        });
        pause(cx, 1200).await;
        let moved = on(handle, cx, |s, _, cx| s.player.read(cx).pip_frame());
        let (frame, st) = (diag(cx), state(cx));
        report.check(
            "glisser vers l'autre coin : la fenêtre PiP y est rouverte",
            moved
                .zip(before_drag)
                .is_some_and(|(m, b)| m.0 < b.0 && m.1 < b.1 && m.0 < 100.0 && m.1 < 100.0),
            format!("{before_drag:?} → {moved:?}"),
        );
        report.check(
            "la vidéo a suivi la fenêtre rouverte, même ouverture",
            frame["frame"][2].as_f64() == Some(w) && st.pip_active && st.load_id == load_id,
            format!("couche {} px {}", frame["frame"], frame["pixels"]),
        );
        let p3 = state(cx).position_seconds.unwrap_or(0.0);
        pause(cx, 1000).await;
        let p4 = state(cx).position_seconds.unwrap_or(0.0);
        report.check(
            "la lecture continue après le changement de coin",
            p4 > p3 + 0.6,
            format!("{p3:.2} → {p4:.2} s"),
        );
    }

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
    on(handle, cx, |s, _, cx| {
        s.notices.clear();
        s.player.update(cx, |p, cx| {
            p.pip_press(tentacle_gpui_player::pip::PipAction::Restore, cx)
        });
    });
    pause(cx, 800).await;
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
