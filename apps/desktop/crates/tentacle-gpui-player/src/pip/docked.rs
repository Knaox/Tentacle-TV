//! Le PiP ANCRÉ (Linux, macOS) — règles pures. L'image réduite vit DANS la fenêtre de l'application :
//! une « carte » (l'image et son cadre) posée dans la zone de la page, qu'elle ne quitte jamais et
//! où la main la déplace librement. Sa place est retenue comme une PART de la course libre sur
//! chaque axe (0 : à gauche, en haut ; 1 : à droite, en bas) — fenêtre redimensionnée, une carte
//! rangée dans un coin y reste, une carte posée ailleurs garde ses proportions. Jamais des points
//! d'écran : un client Wayland ignore où est sa fenêtre, et la carte est une surface FILLE de la
//! fenêtre, qui la suit d'elle-même (Linux : une sous-surface et un popup ; macOS : une fenêtre
//! fille, `macos_docking.rs`).
//!
//! ⚠️ La clé `tentacle_pip_docked_spot` traverse le stockage de l'appareil (`"x,y"`, quatre
//! décimales) : ni renommée, ni reformatée. La référence (Electron) n'en avait pas — son PiP
//! ancré ne quittait pas son coin.

use gpui::App;
use tentacle_gpui_kit::device;

use super::rules::Box2;

const SPOT_KEY: &str = "tentacle_pip_docked_spot";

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

fn stored(spot: Spot) -> String {
    format!("{:.4},{:.4}", spot.x.clamp(0.0, 1.0), spot.y.clamp(0.0, 1.0))
}

/// La place retenue sur l'appareil ; jamais choisie (ou illisible) : le coin bas-droit.
pub fn remembered(cx: &App) -> Spot {
    parse(device::get(SPOT_KEY, cx).as_deref()).unwrap_or_default()
}

/// Retient la place choisie par un GESTE (l'image lâchée, un bord lâché, un cran de molette).
pub fn remember(spot: Spot, cx: &App) {
    device::set(SPOT_KEY, &stored(spot), cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZONE: Box2 = Box2 {
        x: 0.0,
        y: 40.0,
        width: 1440.0,
        height: 860.0,
    };
    const CARD: (f64, f64) = (516.0, 306.0);

    #[test]
    fn the_default_spot_is_the_bottom_right_corner() {
        let at = origin(&ZONE, CARD, 10.0, Spot::default());
        assert_eq!(at, (1440.0 - 516.0 - 10.0, 40.0 + 860.0 - 306.0 - 10.0));
        assert_eq!(held(Spot::default()), (true, true));
    }

    #[test]
    fn the_card_never_leaves_the_zone() {
        assert_eq!(clamp(&ZONE, CARD, 10.0, (-300.0, -300.0)), (10.0, 50.0));
        assert_eq!(clamp(&ZONE, CARD, 10.0, (5000.0, 5000.0)), (914.0, 584.0));
        assert_eq!(clamp(&ZONE, CARD, 10.0, (400.4, 300.6)), (400.0, 301.0));
        // Zone plus petite que la carte : collée au départ, jamais une place négative.
        let tiny = Box2 {
            width: 300.0,
            height: 200.0,
            ..ZONE
        };
        assert_eq!(clamp(&tiny, CARD, 10.0, (120.0, 500.0)), (10.0, 50.0));
    }

    #[test]
    fn a_spot_survives_a_window_resize() {
        let spot = spot_of(&ZONE, CARD, 10.0, (462.0, 50.0), Spot::default());
        assert!((spot.x - 0.5).abs() < 0.01 && spot.y == 0.0, "{spot:?}");
        // Fenêtre deux fois plus large : la carte reste au milieu de sa course, en haut.
        let wide = Box2 { width: 2880.0, ..ZONE };
        let (x, y) = origin(&wide, CARD, 10.0, spot);
        assert!((x - (10.0 + (2880.0 - 516.0 - 20.0) / 2.0)).abs() <= 1.0 && y == 50.0);
        // Dans un coin, elle y reste.
        let corner = spot_of(&ZONE, CARD, 10.0, (914.0, 584.0), Spot::default());
        assert_eq!(origin(&wide, CARD, 10.0, corner), (2880.0 - 516.0 - 10.0, 584.0));
    }

    #[test]
    fn resizing_keeps_the_held_corner_still() {
        let before = Box2 {
            x: 914.0,
            y: 584.0,
            width: 516.0,
            height: 306.0,
        };
        let grown = resized(&ZONE, &before, (676.0, 396.0), 10.0, (true, true));
        assert_eq!((grown.x + grown.width, grown.y + grown.height), (1430.0, 890.0));
        let left = Box2 {
            x: 10.0,
            y: 50.0,
            ..before
        };
        let grown = resized(&ZONE, &left, (676.0, 396.0), 10.0, (false, false));
        assert_eq!((grown.x, grown.y), (10.0, 50.0));
    }

    #[test]
    fn the_bezel_stops_24_points_from_the_edge() {
        // Linux : ombre 14 ; macOS : ombre 4 ; une ombre plus large que la marge : collée au bord.
        assert_eq!(margin_for(14.0), 10.0);
        assert_eq!(margin_for(4.0), 20.0);
        assert_eq!(margin_for(40.0), 0.0);
    }

    #[test]
    fn the_spot_is_stored_and_read_back() {
        let spot = Spot { x: 0.25, y: 1.0 };
        assert_eq!(stored(spot), "0.2500,1.0000");
        assert_eq!(parse(Some("0.2500,1.0000")), Some(spot));
        for bad in [None, Some(""), Some("0.5"), Some("a,b"), Some("1.5,0"), Some("NaN,0")] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
    }
}
