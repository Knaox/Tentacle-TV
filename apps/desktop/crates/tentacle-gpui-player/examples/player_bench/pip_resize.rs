//! L'épreuve « PiP », la TAILLE (Linux) : la molette, un coin et un bord TIRÉS (appui, pointeur
//! tenu, lâcher — remis à la fenêtre PiP par la distribution de GPUI, comme le ferait le
//! compositeur : la position du pointeur est recalculée dans la fenêtre à chaque pas, elle grandit
//! sous lui), les bornes, la largeur retenue. `TENTACLE_PIP_STORE=<fichier>` : un stockage
//! d'appareil gardé d'un lancement à l'autre (la taille retenue se relit au lancement suivant).
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui::{
    App, AsyncApp, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent,
    TouchPhase, WindowHandle, point, px,
};
use tentacle_gpui_kit::device::DeviceStore;
use tentacle_gpui_player::pip::geometry::PipFrame;
use tentacle_gpui_player::pip::{remembered, rules};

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

/// `TENTACLE_PIP_WINDOW=maximized|fullscreen` : la fenêtre du banc agrandie ou en plein écran
/// (l'envol part alors de la vraie place de l'image) ; puis le lecteur renaît à l'échelle de
/// l'écran (`stage.rs`).
pub async fn prepare(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) {
    let _ = handle.update(cx, |_, window, _| {
        match std::env::var("TENTACLE_PIP_WINDOW").as_deref() {
            Ok("maximized") => window.zoom_window(),
            Ok("fullscreen") => window.toggle_fullscreen(),
            _ => {}
        }
    });
    pause(cx, 500).await;
    let _ = handle.update(cx, |stage, window, cx| stage.renew_player(window, cx));
}

type Frame = (f64, f64, f64, f64);

struct Bench<'a> {
    handle: WindowHandle<BenchStage>,
    cx: &'a mut AsyncApp,
}

impl Bench<'_> {
    fn frame(&mut self) -> Frame {
        self.handle
            .update(self.cx, |s, _, cx| s.player.read(cx).pip_frame())
            .expect("fenêtre fermée")
            .unwrap_or_default()
    }

    /// La taille de la VIDÉO dans la fenêtre PiP (cadre ôté).
    fn video(&mut self) -> (f64, f64) {
        let inset = 2.0 * PipFrame::of_platform().inset();
        let f = self.frame();
        (f.2 - inset, f.3 - inset)
    }

    fn input(&mut self, input: PlatformInput) {
        let _ = self
            .handle
            .update(self.cx, |s, _, cx| s.player.update(cx, |p, cx| p.pip_input(input, cx)));
    }

    /// Le pointeur au point d'ÉCRAN `(x, y)` : sa position dans la fenêtre telle qu'elle est posée.
    fn pointer(&mut self, at: (f64, f64), pressed: bool) {
        let f = self.frame();
        self.input(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px((at.0 - f.0) as f32), px((at.1 - f.1) as f32)),
            pressed_button: pressed.then_some(MouseButton::Left),
            modifiers: Default::default(),
        }));
    }

    fn button(&mut self, at: (f64, f64), down: bool) {
        let f = self.frame();
        let position = point(px((at.0 - f.0) as f32), px((at.1 - f.1) as f32));
        self.input(if down {
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Default::default(),
                click_count: 1,
                first_mouse: false,
            })
        } else {
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Default::default(),
                click_count: 1,
            })
        });
    }

    /// Un cran de molette de souris au centre de la fenêtre (3 lignes : ce que GPUI rend sous Linux).
    async fn notch(&mut self, up: bool) {
        let f = self.frame();
        let position = point(px((f.2 / 2.0) as f32), px((f.3 / 2.0) as f32));
        self.pointer((f.0 + f.2 / 2.0, f.1 + f.3 / 2.0), false);
        self.input(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(0.0, if up { 3.0 } else { -3.0 })),
            modifiers: Default::default(),
            touch_phase: TouchPhase::Moved,
            source: Default::default(),
        }));
        // Le glissement de la taille (120 ms) et l'image qui la porte.
        pause(self.cx, 260).await;
    }

    /// Un TIRAGE : appui en `from` (point d'écran), pointeur tenu jusqu'à `from + by` en `steps`
    /// pas d'une image, lâcher ; puis le temps que le changement se pose (mpv suit).
    async fn pull(&mut self, from: (f64, f64), by: (f64, f64), steps: u32) {
        self.pointer(from, false);
        pause(self.cx, 40).await;
        self.button(from, true);
        pause(self.cx, 40).await;
        let mut at = from;
        for step in 1..=steps {
            let t = f64::from(step) / f64::from(steps);
            at = (from.0 + by.0 * t, from.1 + by.1 * t);
            self.pointer(at, true);
            pause(self.cx, 16).await;
        }
        pause(self.cx, 120).await;
        self.button(at, false);
        pause(self.cx, 500).await;
    }
}

fn ratio_kept((w, h): (f64, f64)) -> bool {
    (h - (w * 9.0 / 16.0 + 0.5).floor()).abs() < 0.5
}

/// Les épreuves de taille, fenêtre PiP ouverte (au coin bas-droit, sur une mire 16:9).
pub async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report, stored: bool) {
    let mut b = Bench { handle, cx };
    let inset = PipFrame::of_platform().inset();
    let start = b.frame();
    let (right, bottom) = (start.0 + start.2, start.1 + start.3);
    let pinned = |f: Frame| (f.0 + f.2 - right).abs() < 0.5 && (f.1 + f.3 - bottom).abs() < 0.5;
    let (w0, _) = b.video();

    // La molette : un cran de souris vaut 10 %, le coin tenu par le compositeur ne bouge pas.
    b.notch(true).await;
    pause(b.cx, 400).await;
    let (grown, f) = (b.video(), b.frame());
    report.check(
        "molette : un cran agrandit de 10 %, au ratio, le coin tenu immobile",
        (grown.0 - (w0 * 1.1 + 0.5).floor()).abs() < 0.5 && ratio_kept(grown) && pinned(f),
        format!("{w0} → {} × {}, fenêtre {f:?}", grown.0, grown.1),
    );
    for _ in 0..16 {
        b.notch(false).await;
    }
    pause(b.cx, 400).await;
    let small = b.video();
    report.check(
        "molette : la taille s'arrête à la borne basse (256 × 144)",
        small == (rules::MIN_VIDEO_WIDTH, rules::MIN_VIDEO_HEIGHT) && pinned(b.frame()),
        format!("{} × {}", small.0, small.1),
    );

    // Le COIN libre (haut-gauche) tiré de 300 points vers la gauche et 150 vers le haut.
    let f = b.frame();
    let grab = (f.0 + 6.0, f.1 + 6.0);
    b.pull(grab, (-300.0, -150.0), 18).await;
    let (pulled, f) = (b.video(), b.frame());
    report.check(
        "tirer le coin libre : la fenêtre suit la main, au ratio, le coin d'en face immobile",
        (pulled.0 - (small.0 + 300.0)).abs() < 1.0
            && ratio_kept(pulled)
            && pinned(f)
            && (f.0 - (grab.0 - 300.0 - 6.0)).abs() < 1.0,
        format!("{} × {} → {} × {}, fenêtre {f:?}", small.0, small.1, pulled.0, pulled.1),
    );
    let layer = b
        .handle
        .update(b.cx, |s, _, cx| s.player.read(cx).diagnostics())
        .expect("fenêtre fermée");
    let osd = b
        .handle
        .update(b.cx, |s, _, cx| s.player.read(cx).mpv_property("osd-dimensions/w"))
        .expect("fenêtre fermée")
        .unwrap_or_default();
    report.check(
        "après le tirage : l'image remplit la fenêtre (cadre ôté) et mpv rend à cette taille",
        layer["frame"][0].as_f64() == Some(inset)
            && layer["frame"][2].as_f64() == Some(pulled.0)
            && layer["frame"][3].as_f64() == Some(pulled.1)
            && osd.parse::<f64>().ok() == layer["pixels"][0].as_f64(),
        format!(
            "couche {} px {}, osd-dimensions/w {osd}",
            layer["frame"], layer["pixels"]
        ),
    );

    // Le BORD gauche seul : la largeur mène, la hauteur suit ; un mouvement vertical ne compte pas.
    let f = b.frame();
    b.pull((f.0 + 6.0, f.1 + f.3 / 2.0), (-100.0, 60.0), 10).await;
    let edge = b.video();
    report.check(
        "tirer le bord gauche : la largeur mène, la hauteur suit le ratio",
        (edge.0 - (pulled.0 + 100.0)).abs() < 1.0 && ratio_kept(edge) && pinned(b.frame()),
        format!("{} × {} → {} × {}", pulled.0, pulled.1, edge.0, edge.1),
    );

    // Un appui DANS l'image n'est pas un tirage (c'est le glisser vers un autre coin, au-delà de 24 points).
    let f = b.frame();
    b.pull((f.0 + f.2 * 0.25, f.1 + f.3 * 0.7), (-12.0, -8.0), 4).await;
    report.check(
        "un appui dans l'image ne change pas la taille",
        b.video() == edge && pinned(b.frame()),
        format!("{:?}", b.video()),
    );

    // Les bornes : très loin dehors, 60 % de l'écran (en largeur et en hauteur) ; très loin dedans, 256 × 144.
    let screen = (right + rules::MARGIN, bottom + rules::MARGIN);
    let limit = (screen.0 * 0.6).min(screen.1 * 0.6 * 16.0 / 9.0);
    let f = b.frame();
    b.pull((f.0 + 6.0, f.1 + 6.0), (-6000.0, -4000.0), 12).await;
    let large = b.video();
    report.check(
        "borne haute : la part permise de l'écran (60 %), jamais plus",
        (large.0 - (limit + 0.5).floor()).abs() < 0.5 && ratio_kept(large) && pinned(b.frame()),
        format!("écran {} × {} → {} × {}", screen.0, screen.1, large.0, large.1),
    );
    let f = b.frame();
    b.pull((f.0 + 6.0, f.1 + 6.0), (6000.0, 4000.0), 12).await;
    let tiny = b.video();
    report.check(
        "borne basse : 256 × 144, jamais moins",
        tiny == (rules::MIN_VIDEO_WIDTH, rules::MIN_VIDEO_HEIGHT) && pinned(b.frame()),
        format!("{} × {}", tiny.0, tiny.1),
    );

    // La taille de fin (384 de plus que le minimum) : celle que le lancement suivant doit retrouver.
    let f = b.frame();
    b.pull((f.0 + 6.0, f.1 + 6.0), (-384.0, -216.0), 16).await;
    let chosen = b.video();
    let last = b
        .handle
        .update(b.cx, |s, _, cx| s.player.read(cx).last_pip_width())
        .expect("fenêtre fermée");
    let kept = b.cx.update(|cx| remembered::width(cx));
    report.check(
        "la largeur choisie est retenue au lâcher (réglage de l'appareil)",
        last == Some(chosen.0) && (!stored || kept == Some(chosen.0)),
        format!("{} × {}, lecteur {last:?}, appareil {kept:?}", chosen.0, chosen.1),
    );
}
