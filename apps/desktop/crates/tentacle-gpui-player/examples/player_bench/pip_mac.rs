//! L'épreuve « PiP » de macOS (04/12/2026, K-8, K-10) : ANCRÉE, la fenêtre PiP est la FILLE de la
//! fenêtre de l'application, dans la zone de sa page ; elle la suit déplacée (dans le même tour) et
//! redimensionnée ; la main la PORTE (gardée dans la zone) et TIRE ses bords (ratio, bornes, coin
//! tenu) ; un cran de molette vaut 10 % ; DÉTACHÉE, elle n'est plus fille et se tire aussi. Les
//! gestes passent par la VUE (évènements de GPUI, pointeur d'écran factice) comme ceux de la main.
use gpui::{AsyncApp, PlatformInput, ScrollDelta, ScrollEvent, TouchPhase, WindowHandle, point, px};
use tentacle_gpui_player::pip::PipAction;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

#[path = "pip_mac_hand.rs"]
mod hand;
use hand::{breathe, gesture, hover, input, inside, rect, state};

/// Avant de réduire : la fenêtre du banc À L'ÉCRAN, derrière toutes les autres (jamais devant).
pub fn prepare(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) {
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, _| p.main_behind((80.0, 60.0))));
}

/// La vue du PiP survolée, rendue dans le fichier que dit la variable `var`.
async fn shot(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, var: &str, name: &str) {
    let Ok(path) = std::env::var(var) else { return };
    hover(handle, cx, (60.0, 60.0));
    pause(cx, 400).await;
    let render = handle.update(cx, |s, _, cx| s.player.update(cx, |p, cx| p.pip_render(cx)));
    let saved = render.ok().flatten().map(|image| image.save(&path).is_ok());
    report.check(name, saved == Some(true), path);
}

pub async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    pause(cx, 500).await; // l'envol d'entrée (280 ms) et la place
    let s0 = state(handle, cx);
    report.fact("ancree_au_depart", &s0);
    let (card, page) = (rect(&s0["frame"]), rect(&s0["page"]));
    report.check(
        "ancrée : fille de la fenêtre de l'application, DANS la zone de sa page",
        s0["mode"] == "docked" && s0["child"] == true && inside(card, page),
        format!("carte {card:?}, page {page:?}"),
    );
    breathe(cx).await;

    // La fenêtre de l'application déplacée : la carte la suit DANS LE MÊME TOUR (le serveur de
    // fenêtres déplace la fille), sans attendre d'avis.
    let main = handle.update(cx, |s, _, cx| {
        s.player.update(cx, |p, _| p.reframe_main(-140.0, 90.0, 0.0, 0.0))
    });
    let s1 = state(handle, cx);
    let moved = rect(&s1["frame"]);
    report.check(
        "la fenêtre de l'application déplacée : la carte la suit, sans retard",
        (moved[0] - (card[0] - 140.0)).abs() < 0.5 && (moved[1] - (card[1] + 90.0)).abs() < 0.5,
        format!("{card:?} → {moved:?} (fenêtre {main:?})"),
    );
    breathe(cx).await;
    // Redimensionnée plus petite : la carte reste dans la zone, dans son coin.
    handle
        .update(cx, |s, _, cx| {
            s.player.update(cx, |p, _| p.reframe_main(0.0, 0.0, -420.0, -260.0))
        })
        .ok();
    pause(cx, 150).await;
    let s2 = state(handle, cx);
    let (small, page2) = (rect(&s2["frame"]), rect(&s2["page"]));
    report.check(
        "fenêtre rétrécie : la carte reste DANS la page, à sa place (coin bas-droit)",
        inside(small, page2) && (page2[0] + page2[2] - (small[0] + small[2]) - 20.0).abs() < 1.0,
        format!("carte {small:?}, page {page2:?}"),
    );
    breathe(cx).await;
    handle
        .update(cx, |s, _, cx| {
            s.player.update(cx, |p, _| p.reframe_main(140.0, -90.0, 420.0, 260.0))
        })
        .ok();
    pause(cx, 150).await;

    // La main PORTE la carte : 300 points à gauche, 200 en haut, puis très loin (gardée dans la page).
    let s3 = state(handle, cx);
    let (c3, page3) = (rect(&s3["frame"]), rect(&s3["page"]));
    // L'image, à gauche des boutons du centre (un appui SUR la lecture la mettrait en pause).
    let centre = (40.0, c3[3] / 2.0);
    let screen = (c3[0] + centre.0, c3[1] + centre.1);
    gesture(handle, cx, centre, screen, (-300.0, -200.0)).await;
    let c4 = rect(&state(handle, cx)["frame"]);
    report.check(
        "portée : la carte suit la main (−300, −200)",
        (c4[0] - (c3[0] - 300.0)).abs() < 1.0 && (c4[1] - (c3[1] - 200.0)).abs() < 1.0,
        format!("{c3:?} → {c4:?}"),
    );
    breathe(cx).await;
    let screen = (c4[0] + centre.0, c4[1] + centre.1);
    gesture(handle, cx, centre, screen, (-5000.0, -5000.0)).await;
    let s5 = state(handle, cx);
    let c5 = rect(&s5["frame"]);
    report.check(
        "portée très loin : la carte s'arrête à la marge de la page, jamais dehors",
        inside(c5, page3) && (c5[0] - page3[0] - 20.0).abs() < 1.0 && (c5[1] - page3[1] - 20.0).abs() < 1.0,
        format!("carte {c5:?}, page {page3:?}, place {}", s5["spot"]),
    );
    breathe(cx).await;
    report.check(
        "en haut à gauche : ce sont le bord droit et le bas qui se tirent",
        s5["grips"]["right"] == true && s5["grips"]["bottom"] == true && s5["grips"]["left"] == false,
        &s5["grips"],
    );

    // La main TIRE le coin bas-droit (+120, +40) : le coin haut-gauche ne bouge pas, le ratio tient.
    let corner = (c5[2] - 3.0, c5[3] - 3.0);
    let screen = (c5[0] + corner.0, c5[1] + corner.1);
    hover(handle, cx, corner);
    gesture(handle, cx, corner, screen, (120.0, 40.0)).await;
    let s6 = state(handle, cx);
    let (c6, v6) = (rect(&s6["frame"]), rect(&s6["video"]));
    report.check(
        "bord tiré : plus grande, le coin tenu immobile, au ratio de l'image",
        c6[2] > c5[2] + 40.0
            && (c6[0] - c5[0]).abs() < 0.5
            && (c6[1] - c5[1]).abs() < 0.5
            && (v6[0] / v6[1] - 16.0 / 9.0).abs() < 0.02,
        format!("{c5:?} → {c6:?}, vidéo {} × {}", v6[0], v6[1]),
    );
    breathe(cx).await;
    let corner = (c6[2] - 3.0, c6[3] - 3.0);
    gesture(
        handle,
        cx,
        corner,
        (c6[0] + corner.0, c6[1] + corner.1),
        (4000.0, 4000.0),
    )
    .await;
    let (c7, v7) = (rect(&state(handle, cx)["frame"]), rect(&state(handle, cx)["video"]));
    // 45 % de la page, en largeur ET en hauteur (la règle commune, `rules::width_limits`).
    let zone = tentacle_gpui_player::pip::rules::Box2 {
        x: page3[0],
        y: page3[1],
        width: page3[2],
        height: page3[3],
    };
    let max = tentacle_gpui_player::pip::rules::width_limits(16.0 / 9.0, &zone, 0.45).max;
    report.check(
        "tirée très loin : 45 % de la page au plus (largeur et hauteur)",
        (v7[0] - max.round()).abs() <= 1.0 && inside(c7, page3),
        format!(
            "vidéo {} × {} (borne {max:.0}, page {} × {})",
            v7[0], v7[1], page3[2], page3[3]
        ),
    );
    breathe(cx).await;
    let corner = (c7[2] - 3.0, c7[3] - 3.0);
    gesture(
        handle,
        cx,
        corner,
        (c7[0] + corner.0, c7[1] + corner.1),
        (-4000.0, -4000.0),
    )
    .await;
    let v8 = rect(&state(handle, cx)["video"]);
    report.check(
        "tirée vers l'intérieur : 256 × 144 au moins",
        v8[0] == 256.0 && v8[1] == 144.0,
        format!("{v8:?}"),
    );
    // Un cran de molette : 10 %.
    let before = rect(&state(handle, cx)["video"])[0];
    input(
        handle,
        cx,
        PlatformInput::Scroll(ScrollEvent {
            position: point(px(60.0), px(60.0)),
            delta: ScrollDelta::Lines(point(0.0, 3.0)),
            modifiers: Default::default(),
            touch_phase: TouchPhase::Moved,
            source: Default::default(),
        }),
    );
    breathe(cx).await;
    pause(cx, 300).await;
    let after = rect(&state(handle, cx)["video"])[0];
    report.check(
        "un cran de molette : 10 %",
        (after / before - 1.1).abs() < 0.01,
        format!("{before} → {after}"),
    );
    breathe(cx).await;
    shot(
        handle,
        cx,
        report,
        "TENTACLE_PIP_SHOT_DOCKED",
        "rendu de la carte ancrée (survolée)",
    )
    .await;

    // DÉTACHER : plus fille de l'application ; ses bords se tirent toujours.
    let _ = handle.update(cx, |s, _, cx| {
        s.player
            .update(cx, |p, cx| p.pip_press(PipAction::SetDocked(false), cx))
    });
    pause(cx, 500).await;
    let f0 = state(handle, cx);
    report.fact("detachee", &f0);
    let c = rect(&f0["frame"]);
    report.check(
        "détachée : plus fille de la fenêtre de l'application",
        f0["mode"] == "floating" && f0["child"] == false,
        &f0["child"],
    );
    breathe(cx).await;
    let g = &f0["grips"];
    let corner = (
        if g["left"] == true { 3.0 } else { c[2] - 3.0 },
        if g["top"] == true { 3.0 } else { c[3] - 3.0 },
    );
    let push = (if g["left"] == true { -80.0 } else { 80.0 }, 0.0);
    gesture(handle, cx, corner, (c[0] + corner.0, c[1] + corner.1), push).await;
    let c2 = rect(&state(handle, cx)["frame"]);
    report.check(
        "détachée : un bord tiré l'agrandit aussi",
        c2[2] > c[2] + 60.0,
        format!("{c:?} → {c2:?}"),
    );
    breathe(cx).await;
    shot(
        handle,
        cx,
        report,
        "TENTACLE_PIP_SHOT_FLOATING",
        "rendu de la fenêtre détachée (survolée)",
    )
    .await;
    // Épingler de nouveau : fille, à sa place retenue (en haut à gauche de la page).
    let _ = handle.update(cx, |s, _, cx| {
        s.player.update(cx, |p, cx| p.pip_press(PipAction::SetDocked(true), cx))
    });
    pause(cx, 500).await;
    let d = state(handle, cx);
    let (cd, pd) = (rect(&d["frame"]), rect(&d["page"]));
    report.check(
        "épinglée de nouveau : fille, à sa place retenue dans la page",
        d["child"] == true && inside(cd, pd) && (cd[0] - pd[0] - 20.0).abs() < 1.0,
        format!("carte {cd:?}, page {pd:?}"),
    );
    breathe(cx).await;
}
