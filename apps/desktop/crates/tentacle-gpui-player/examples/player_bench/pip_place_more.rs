//! L'épreuve « PiP », la PLACE (Linux), suite (05/12/2026, demande de Damien : « bouger le PiP où on
//! veut dans l'app sans jamais forcer un emplacement, ne doit jamais déborder de la page ») : lâchée
//! au milieu, la carte y reste, sans aimant ; fenêtre rétrécie, plus petite que la carte, en plein
//! écran, la carte suit le bord qu'elle tient, n'en déborde jamais, et revient à sa place ; le
//! bouton « détacher » (par son canal) ne fait rien — un seul mode.
use gpui::{px, size};
use tentacle_gpui_player::contract::PipMode;
use tentacle_gpui_player::pip::geometry::PipFrame;
use tentacle_gpui_player::pip::{PipAction, docked, rules};

use super::place::{layer, playing, window_size};
use super::resize::{Bench, Frame};
use crate::report::{Report, pause};

/// La carte entière dans la fenêtre de taille `zone`, à la marge de ses bords.
fn inside(f: Frame, zone: (f64, f64), margin: f64) -> bool {
    f.0 >= margin - 0.5
        && f.1 >= margin - 0.5
        && f.0 + f.2 <= zone.0 - margin + 0.5
        && f.1 + f.3 <= zone.1 - margin + 0.5
}

fn resize_to(b: &mut Bench<'_>, to: (f64, f64)) {
    let _ = b.handle.update(b.cx, |_, window, _| {
        window.resize(size(px(to.0 as f32), px(to.1 as f32)));
    });
}

/// Porte la carte pour que son coin haut-gauche arrive en `to`.
async fn carry_to(b: &mut Bench<'_>, to: (f64, f64)) {
    let f = b.frame();
    let grab = (f.0 + f.2 * 0.3, f.1 + f.3 * 0.7);
    b.pull(grab, (to.0 - f.0, to.1 - f.1), 12).await;
}

pub async fn run(b: &mut Bench<'_>, report: &mut Report, load_id: u64) {
    let margin = rules::MARGIN + 4.0 - PipFrame::of_platform().shadow;
    let zone = window_size(b);
    // 1. Lâchée en un point quelconque du milieu : elle y est, et y reste.
    let f = b.frame();
    let aim = (((zone.0 - f.2) * 0.41).round(), ((zone.1 - f.3) * 0.37).round());
    carry_to(b, aim).await;
    let dropped = b.frame();
    pause(b.cx, 900).await;
    let later = b.frame();
    let place = b.cx.update(|cx| docked::remembered_place(cx));
    report.check(
        "lâchée au milieu : la carte est où la main l'a laissée, et y reste (aucun aimant)",
        (dropped.0 - aim.0).abs() < 1.5 && (dropped.1 - aim.1).abs() < 1.5 && later == dropped,
        format!("visée {aim:?} → {dropped:?} puis {later:?}, retenue {place:?}"),
    );
    // 2. Près du haut et de la gauche : la fenêtre rétrécit, la carte ne bouge pas.
    carry_to(b, (margin + 37.0, margin + 29.0)).await;
    let near = b.frame();
    resize_to(b, (zone.0 - 300.0, zone.1 - 160.0));
    pause(b.cx, 900).await;
    let (small, kept) = (window_size(b), b.frame());
    report.check(
        "fenêtre rétrécie : la carte posée près du haut-gauche ne bouge pas (sa taille suit les 45 %)",
        (kept.0, kept.1) == (near.0, near.1) && inside(kept, small, margin),
        format!("fenêtre {small:?} : {near:?} → {kept:?}"),
    );
    resize_to(b, zone);
    pause(b.cx, 900).await;
    // 3. Près du bas et de la droite : elle suit ces bords, au même écart.
    let f = b.frame();
    carry_to(b, (zone.0 - margin - f.2 - 50.0, zone.1 - margin - f.3 - 40.0)).await;
    let near = b.frame();
    let gaps = |f: Frame, z: (f64, f64)| ((z.0 - margin - f.0 - f.2).round(), (z.1 - margin - f.1 - f.3).round());
    resize_to(b, (zone.0 - 300.0, zone.1 - 160.0));
    pause(b.cx, 900).await;
    let (small, kept) = (window_size(b), b.frame());
    report.check(
        "fenêtre rétrécie : la carte posée près du bas-droit suit ces bords, au même écart",
        gaps(kept, small) == gaps(near, zone) && inside(kept, small, margin),
        format!(
            "écarts {:?} → {:?}, carte {kept:?}",
            gaps(near, zone),
            gaps(kept, small)
        ),
    );
    // 4. Une fenêtre plus petite que la carte : la carte rétrécit, ne déborde jamais ; puis revient.
    resize_to(b, (280.0, 170.0));
    pause(b.cx, 1100).await;
    let (tiny, squeezed, l) = (window_size(b), b.frame(), layer(b));
    let inset = PipFrame::of_platform().inset();
    report.check(
        "fenêtre plus petite que la carte : la carte (et l'image) restent dans la fenêtre",
        inside(squeezed, tiny, margin)
            && l["frame"][0].as_f64() == Some(squeezed.0 + inset)
            && l["frame"][2].as_f64() == Some(squeezed.2 - 2.0 * inset),
        format!("fenêtre {tiny:?} : carte {squeezed:?}, couche {}", l["frame"]),
    );
    resize_to(b, zone);
    pause(b.cx, 1100).await;
    let back = b.frame();
    report.check(
        "fenêtre rendue : la carte retrouve sa taille et sa place",
        back == near,
        format!("{near:?} → {back:?}"),
    );
    // 5. Plein écran et retour : au même écart des bords tenus, puis à sa place.
    let _ = b.handle.update(b.cx, |_, window, _| window.toggle_fullscreen());
    pause(b.cx, 1500).await;
    let (full, wide) = (window_size(b), b.frame());
    let _ = b.handle.update(b.cx, |_, window, _| window.toggle_fullscreen());
    pause(b.cx, 1500).await;
    let again = b.frame();
    report.check(
        "plein écran : la carte garde son écart aux bords tenus, puis revient à sa place",
        gaps(wide, full) == gaps(near, zone) && inside(wide, full, margin) && again == near,
        format!("plein écran {full:?} : {wide:?} ; rendue : {again:?}"),
    );
    // 6. « Détacher » par le canal : un seul mode, rien ne change, la lecture continue.
    let before = (b.frame(), playing(b));
    let _ = b.handle.update(b.cx, |s, _, cx| {
        s.player
            .update(cx, |p, cx| p.pip_press(PipAction::SetDocked(false), cx))
    });
    pause(b.cx, 900).await;
    let mode = b.handle.update(b.cx, |s, _, cx| s.player.read(cx).pip_mode());
    let after = (b.frame(), playing(b));
    report.check(
        "« détacher » ne fait rien sous Linux : ancrée, même place, même ouverture, la lecture continue",
        mode.ok().flatten() == Some(PipMode::Docked)
            && after.0 == before.0
            && after.1.0
            && after.1.1 == load_id
            && after.1.2 > before.1.2 + 0.5,
        format!("{:?} → {:?}, {:.2} → {:.2} s", before.0, after.0, before.1.2, after.1.2),
    );
}
