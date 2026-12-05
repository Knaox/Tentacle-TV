//! Le PiP ANCRÉ (Linux, macOS) — règles pures. L'image réduite vit DANS la fenêtre de l'application :
//! une « carte » (l'image et son cadre) posée dans la zone de la page, qu'elle ne quitte jamais et
//! où la main la déplace librement. Jamais des points d'écran : un client Wayland ignore où est sa
//! fenêtre, et la carte est une surface FILLE de la fenêtre, qui la suit d'elle-même (Linux : une
//! sous-surface et un popup ; macOS : une fenêtre fille, `macos_docking.rs`).
//!
//! Deux façons de retenir la place :
//! - macOS : une PART de la course libre sur chaque axe (`Spot` ; 0 : à gauche, en haut ; 1 : à
//!   droite, en bas) ;
//! - Linux (05/12/2026, demande de Damien : « bouger le PiP où on veut dans l'app sans jamais
//!   forcer un emplacement, ne doit jamais déborder de la page ») : la carte se pose EXACTEMENT où
//!   la main la lâche — ni aimant vers un coin, ni place préférée —, retenue par axe comme son
//!   ÉCART AU BORD LE PLUS PROCHE (`Place`). Fenêtre rapetissée, agrandie, en plein écran, la carte
//!   suit ce bord à la même distance ; elle n'est repoussée que si elle n'y tient plus, et revient
//!   à sa place quand la zone le permet de nouveau. Le PiP qui grandit garde ce coin immobile.
//!   La carte n'est jamais plus grande que la zone moins ses marges (`fit`). Règle commune à tout
//!   PiP de Linux, Wayland comme X11.
//!
//! ⚠️ Les clés `tentacle_pip_docked_spot` (`"x,y"`, quatre décimales) et `tentacle_pip_docked_place`
//! (`"r24,b0"`) traversent le stockage de l'appareil : ni renommées, ni reformatées. La référence
//! (Electron) n'en avait pas — son PiP ancré ne quittait pas son coin.

use gpui::App;
use tentacle_gpui_kit::device;

use super::rules::Box2;

const SPOT_KEY: &str = "tentacle_pip_docked_spot";
const PLACE_KEY: &str = "tentacle_pip_docked_place";

/// La place de la carte : la part de la course libre, par axe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
}

impl Default for Spot {
    /// Jamais déplacée : en bas à droite, le coin de la référence.
    fn default() -> Self {
        Self { x: 1.0, y: 1.0 }
    }
}

/// La marge de la carte au bord de la zone : le liseré de l'image s'arrête à 24 points du bord,
/// comme dans la référence — l'ombre du cadre mord sur la marge (Linux 10, macOS 20).
pub fn margin() -> f64 {
    margin_for(super::geometry::PipFrame::of_platform().shadow)
}

fn margin_for(shadow: f64) -> f64 {
    (super::rules::MARGIN + 4.0 - shadow).max(0.0)
}

/// La course libre d'une carte de taille `card` dans `zone`, à `margin` de ses bords.
fn run(zone: &Box2, card: (f64, f64), margin: f64) -> (f64, f64) {
    (
        (zone.width - card.0 - 2.0 * margin).max(0.0),
        (zone.height - card.1 - 2.0 * margin).max(0.0),
    )
}

/// Le coin haut-gauche de la carte posée en `spot` (repère de la fenêtre, points entiers).
pub fn origin(zone: &Box2, card: (f64, f64), margin: f64, spot: Spot) -> (f64, f64) {
    let (rx, ry) = run(zone, card, margin);
    (
        (zone.x + margin + rx * spot.x.clamp(0.0, 1.0)).round(),
        (zone.y + margin + ry * spot.y.clamp(0.0, 1.0)).round(),
    )
}

/// Le coin haut-gauche demandé en `at`, gardé dans la zone : la carte n'en déborde jamais.
pub fn clamp(zone: &Box2, card: (f64, f64), margin: f64, at: (f64, f64)) -> (f64, f64) {
    let (rx, ry) = run(zone, card, margin);
    let (x0, y0) = (zone.x + margin, zone.y + margin);
    (at.0.clamp(x0, x0 + rx).round(), at.1.clamp(y0, y0 + ry).round())
}

/// La place que dit un coin haut-gauche ; un axe sans course garde la part de `before`.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn spot_of(zone: &Box2, card: (f64, f64), margin: f64, at: (f64, f64), before: Spot) -> Spot {
    let (rx, ry) = run(zone, card, margin);
    let part = |value: f64, start: f64, run: f64, kept: f64| {
        if run > 0.0 {
            ((value - start) / run).clamp(0.0, 1.0)
        } else {
            kept
        }
    };
    Spot {
        x: part(at.0, zone.x + margin, rx, before.x),
        y: part(at.1, zone.y + margin, ry, before.y),
    }
}

/// Le coin de la zone qui « tient » la carte (le plus proche) : `(à droite, en bas)`. Ses bords
/// d'en face se tirent, elle grandit vers le milieu de la fenêtre.
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn held(spot: Spot) -> (bool, bool) {
    (spot.x >= 0.5, spot.y >= 0.5)
}

/// Une autre taille : le coin tenu de `before` ne bouge pas, puis la carte est gardée dans la zone.
pub fn resized(zone: &Box2, before: &Box2, card: (f64, f64), margin: f64, held: (bool, bool)) -> Box2 {
    let x = if held.0 {
        before.x + before.width - card.0
    } else {
        before.x
    };
    let y = if held.1 {
        before.y + before.height - card.1
    } else {
        before.y
    };
    let (x, y) = clamp(zone, card, margin, (x, y));
    Box2 {
        x,
        y,
        width: card.0,
        height: card.1,
    }
}

fn parse(raw: Option<&str>) -> Option<Spot> {
    let (x, y) = raw?.trim().split_once(',')?;
    let part = |text: &str| {
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
    };
    Some(Spot {
        x: part(x)?,
        y: part(y)?,
    })
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
fn stored(spot: Spot) -> String {
    format!("{:.4},{:.4}", spot.x.clamp(0.0, 1.0), spot.y.clamp(0.0, 1.0))
}

/// La place retenue sur l'appareil ; jamais choisie (ou illisible) : le coin bas-droit.
pub fn remembered(cx: &App) -> Spot {
    parse(device::get(SPOT_KEY, cx).as_deref()).unwrap_or_default()
}

/// Retient la place choisie par un GESTE (l'image lâchée, un bord lâché, un cran de molette).
#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn remember(spot: Spot, cx: &App) {
    device::set(SPOT_KEY, &stored(spot), cx);
}

#[path = "docked_place.rs"]
mod place;
#[cfg_attr(not(target_os = "linux"), allow(unused_imports))]
pub use place::{Edge, Place, fit, origin_at, place_of};

/// Linux : la place retenue sur l'appareil ; jamais choisie (ou illisible) : `None`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn remembered_place(cx: &App) -> Option<Place> {
    place::parse(device::get(PLACE_KEY, cx).as_deref())
}

/// Linux : retient la place choisie par un GESTE (la carte lâchée, un bord lâché, un cran de molette).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn remember_place(place: Place, cx: &App) {
    device::set(PLACE_KEY, &place::stored(place), cx);
}

#[cfg(test)]
#[path = "docked_tests.rs"]
mod tests;
