//! L'épreuve « PiP », la PLACE (Linux). ANCRÉE (le défaut) : la carte vit dans la fenêtre du banc
//! — la main la porte où elle veut, jamais hors de la fenêtre ; sa place est retenue ; fenêtre
//! redimensionnée, elle la suit ; le bouton d'ancrage la détache (superposition dans un coin de
//! l'écran) puis l'épingle de nouveau. FLOTTANTE (`TENTACLE_PIP_MODE=floating`) : un glisser franc
//! la rouvre dans un autre coin. Et le stockage d'appareil du banc (`TENTACLE_PIP_STORE`).
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui::{App, AsyncApp, WindowHandle, px, size};
use tentacle_gpui_kit::device::DeviceStore;
use tentacle_gpui_player::contract::PipMode;
use tentacle_gpui_player::pip::geometry::PipFrame;
use tentacle_gpui_player::pip::{PipAction, docked, rules};
use tentacle_gpui_player::video::Player;

use super::resize::Bench;
use crate::report::{Report, pause};
use crate::stage::BenchStage;

/// Un stockage d'appareil dans un fichier JSON (le banc n'a pas celui de l'app).
struct FileStore {
    path: String,
    map: RefCell<BTreeMap<String, String>>,
}

impl FileStore {
    fn save(&self) {
        let _ = std::fs::write(
            &self.path,
            serde_json::to_string(&*self.map.borrow()).unwrap_or_default(),
        );
    }
}

impl DeviceStore for FileStore {
    fn get(&self, key: &str) -> Option<String> {
        self.map.borrow().get(key).cloned()
    }
    fn set(&self, key: &str, value: &str) {
        self.map.borrow_mut().insert(key.into(), value.into());
        self.save();
    }
    fn remove(&self, key: &str) {
        self.map.borrow_mut().remove(key);
        self.save();
    }
}

/// Pose le stockage du banc, s'il est demandé. `true` : la taille retenue se vérifie.
pub fn install_store(cx: &mut App) -> bool {
    let Ok(path) = std::env::var("TENTACLE_PIP_STORE") else {
        return false;
    };
    let map = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let store = FileStore {
        path,
        map: RefCell::new(map),
    };
    tentacle_gpui_kit::device::install(Rc::new(store), cx);
    true
}

/// Ce que fait la scène de l'app (`stage/pip.rs`) : dire au lecteur la fenêtre où il vit — à la
/// réduction, puis à chacun de ses changements (ancré, le PiP y reprend sa place).
pub fn watch_home(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) {
    let _ = handle.update(cx, |_, window, cx| {
        Player::pip_home(window, 0.0, cx);
        cx.observe_window_bounds(window, |stage, window, cx| {
            Player::pip_home(window, 0.0, cx);
            stage.player.update(cx, |player, cx| player.pip_home_changed(cx));
        })
        .detach();
    });
}

pub async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, w: f64, load_id: u64) {
    let mut b = Bench::new(handle, cx);
    match b.docked {
        true => carried(&mut b, report, load_id).await,
        false => corner(&mut b, report, w, load_id).await,
    }
}

fn layer(b: &mut Bench<'_>) -> serde_json::Value {
    let read = b.handle.update(b.cx, |s, _, cx| s.player.read(cx).diagnostics());
    read.expect("fenêtre fermée")
}

fn playing(b: &mut Bench<'_>) -> (bool, u64, f64) {
    let read = b.handle.update(b.cx, |s, _, cx| {
        let state = s.player.read(cx).state().clone();
        (state.pip_active, state.load_id, state.position_seconds.unwrap_or(0.0))
    });
    read.expect("fenêtre fermée")
}

/// La fenêtre du banc : sa taille, en points.
fn window_size(b: &mut Bench<'_>) -> (f64, f64) {
    let read = b.handle.update(b.cx, |_, window, _| window.viewport_size());
    let size = read.expect("fenêtre fermée");
    (f64::from(f32::from(size.width)), f64::from(f32::from(size.height)))
}

/// ANCRÉE : la carte se porte dans la fenêtre, n'en sort pas, la suit, se détache et se rattache.
async fn carried(b: &mut Bench<'_>, report: &mut Report, load_id: u64) {
    let (inset, frame) = (PipFrame::of_platform().inset(), PipFrame::of_platform());
    let margin = rules::MARGIN + 4.0 - frame.shadow;
    let (zone, f0) = (window_size(b), b.frame());
    // La main porte la carte de 300 points vers la gauche et 200 vers le haut.
    b.pull((f0.0 + f0.2 * 0.3, f0.1 + f0.3 * 0.75), (-300.0, -200.0), 14)
        .await;
    let (f1, l1) = (b.frame(), layer(b));
    report.check(
        "porter la carte : elle suit la main, à sa taille, l'image avec elle",
        (f1.0 - (f0.0 - 300.0)).abs() < 1.5
            && (f1.1 - (f0.1 - 200.0)).abs() < 1.5
            && (f1.2, f1.3) == (f0.2, f0.3)
            && l1["frame"][0].as_f64() == Some(f1.0 + inset)
            && l1["frame"][1].as_f64() == Some(f1.1 + inset),
        format!("{f0:?} → {f1:?}, couche {}", l1["frame"]),
    );
    let spot = b.cx.update(|cx| docked::remembered(cx));
    report.fact("place_retenue (part de la course, x / y)", format!("{spot:?}"));
    // Très loin dehors : elle s'arrête à la marge de la fenêtre, de chaque côté.
    let f = b.frame();
    b.pull((f.0 + f.2 * 0.3, f.1 + f.3 * 0.75), (-6000.0, -4000.0), 10)
        .await;
    let top_left = b.frame();
    let f = b.frame();
    b.pull((f.0 + f.2 * 0.3, f.1 + f.3 * 0.75), (6000.0, 4000.0), 10).await;
    let bottom_right = b.frame();
    report.check(
        "la carte ne sort jamais de la fenêtre (très loin dehors, des deux côtés)",
        (top_left.0, top_left.1) == (margin, margin)
            && (bottom_right.0 + bottom_right.2 - (zone.0 - margin)).abs() < 1.0
            && (bottom_right.1 + bottom_right.3 - (zone.1 - margin)).abs() < 1.0,
        format!("fenêtre {zone:?} : {top_left:?} puis {bottom_right:?}"),
    );
    // La fenêtre RÉTRÉCIT puis reprend sa taille : la carte, rangée dans son coin, y reste.
    let followed = |b: &mut Bench<'_>, to: (f64, f64)| {
        let _ = b.handle.update(b.cx, |_, window, _| {
            window.resize(size(px(to.0 as f32), px(to.1 as f32)));
        });
    };
    followed(b, (zone.0 - 320.0, zone.1 - 180.0));
    pause(b.cx, 900).await;
    let (small, shrunk, l2) = (window_size(b), b.frame(), layer(b));
    report.check(
        "fenêtre rétrécie : la carte reste dans son coin, dedans, l'image avec elle",
        (shrunk.0 + shrunk.2 - (small.0 - margin)).abs() < 1.0
            && (shrunk.1 + shrunk.3 - (small.1 - margin)).abs() < 1.0
            && l2["frame"][0].as_f64() == Some(shrunk.0 + inset),
        format!("fenêtre {small:?} : carte {shrunk:?}, couche {}", l2["frame"]),
    );
    followed(b, zone);
    pause(b.cx, 900).await;
    // Le bouton d'ancrage : détachée (la superposition, repère de l'ÉCRAN), puis épinglée de nouveau.
    let press = |b: &mut Bench<'_>, docked: bool| {
        let _ = b.handle.update(b.cx, |s, _, cx| {
            s.player
                .update(cx, |p, cx| p.pip_press(PipAction::SetDocked(docked), cx))
        });
    };
    let mode = |b: &mut Bench<'_>| {
        let read = b.handle.update(b.cx, |s, _, cx| s.player.read(cx).pip_mode());
        read.expect("fenêtre fermée")
    };
    press(b, false);
    pause(b.cx, 900).await;
    let (floating, away, p1) = (mode(b), layer(b), playing(b));
    pause(b.cx, 900).await;
    let p2 = playing(b);
    report.check(
        "détacher : le PiP passe en superposition, même ouverture, la lecture continue",
        floating == Some(PipMode::Floating)
            && away["frame"][0].as_f64() == Some(inset)
            && p1.0
            && p1.1 == load_id
            && p2.2 > p1.2 + 0.5,
        format!("{floating:?}, couche {}, {:.2} → {:.2} s", away["frame"], p1.2, p2.2),
    );
    press(b, true);
    pause(b.cx, 900).await;
    let (again, back, card, p3) = (mode(b), layer(b), b.frame(), playing(b));
    pause(b.cx, 900).await;
    let p4 = playing(b);
    report.check(
        "épingler : le PiP revient dans la fenêtre, à sa place, même ouverture, la lecture continue",
        again == Some(PipMode::Docked)
            && back["frame"][0].as_f64() == Some(card.0 + inset)
            && (card.0 + card.2 - (zone.0 - margin)).abs() < 1.0
            && p3.1 == load_id
            && p4.2 > p3.2 + 0.5,
        format!(
            "{again:?}, carte {card:?}, couche {}, {:.2} → {:.2} s",
            back["frame"], p3.2, p4.2
        ),
    );
}

/// FLOTTANTE : un glisser franc vers le coin opposé — la fenêtre (en superposition, immobile) est
/// ROUVERTE en haut à gauche ; la vidéo la suit, la lecture continue, rien n'est rechargé.
async fn corner(b: &mut Bench<'_>, report: &mut Report, w: f64, load_id: u64) {
    let before_drag = b.frame();
    let _ = b.handle.update(b.cx, |s, _, cx| {
        s.player.update(cx, |p, cx| p.pip_drag(-4000.0, -3000.0, cx))
    });
    pause(b.cx, 1200).await;
    let (moved, frame, st) = (b.frame(), layer(b), playing(b));
    report.check(
        "glisser vers l'autre coin : la fenêtre PiP y est rouverte",
        moved.0 < before_drag.0 && moved.1 < before_drag.1 && moved.0 < 100.0 && moved.1 < 100.0,
        format!("{before_drag:?} → {moved:?}"),
    );
    report.check(
        "la vidéo a suivi la fenêtre rouverte, même ouverture",
        frame["frame"][2].as_f64() == Some(w) && st.0 && st.1 == load_id,
        format!("couche {} px {}", frame["frame"], frame["pixels"]),
    );
    pause(b.cx, 1000).await;
    let after = playing(b);
    report.check(
        "la lecture continue après le changement de coin",
        after.2 > st.2 + 0.6,
        format!("{:.2} → {:.2} s", st.2, after.2),
    );
}
