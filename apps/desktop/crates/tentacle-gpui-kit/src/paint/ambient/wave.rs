//! LA LUMIÈRE VOYAGE : quand les couleurs changent, la neuve se RÉPAND depuis l'endroit touché, comme une onde, au lieu
//! de monter partout à la fois. Deux disques aux bords très doux, peints en deux aplats par image :
//! - sous la page, le sol neuf, qui recouvre l'ancien en s'élargissant (`ground`) ;
//! - sur elle, un souffle de la couleur vive, qui s'éteint en avançant (`glow`) — seulement pour un geste : un simple
//!   survol n'éclaire pas la page.
//!
//! Elle suit le passage des couleurs (`theme::live`), donc ne redemande aucune image, et s'interrompt avec lui : un
//! autre titre choisi en route repart de l'endroit neuf. Mouvement réduit : il n'y a pas de passage, donc pas d'onde.
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corners, Hsla, Pixels, Point, Window, canvas, point, prelude::*, px, size,
};

use crate::theme::{self, Skin, ThemeMode, live};

/// Un geste compte pour le changement de couleurs qui le suit de si près (l'image d'un titre peut se faire attendre).
const GESTURE: Duration = Duration::from_millis(1500);
/// Le bord du disque, en part de son rayon ; ce qu'il lui faut dépasser pour ne plus se voir.
const SOFT: f32 = 0.42;
const REACH: f32 = 1.5;
/// Le souffle, au départ : en sombre, en clair.
const GLOW: [f32; 2] = [0.34, 0.26];

thread_local! {
    static TOUCHED: Cell<Option<(Point<Pixels>, Instant)>> = const { Cell::new(None) };
    static WAVE: Cell<Option<Wave>> = const { Cell::new(None) };
}

#[derive(Clone, Copy)]
struct Wave {
    to: Skin,
    from: Point<Pixels>,
    gesture: bool,
}

/// Un appui, où qu'il soit : la coquille le dit.
pub fn touched(at: Point<Pixels>) {
    TOUCHED.set(Some((at, Instant::now())));
}

/// L'onde de cette image, et son avancée (0 → 1). La première image d'un passage en fixe le départ.
fn now(window: &Window) -> Option<(Wave, f32)> {
    let Some((to, t)) = live::heading() else {
        WAVE.set(None);
        return None;
    };
    let wave = match WAVE.get().filter(|wave| wave.to == to) {
        Some(wave) => wave,
        None => {
            let gesture = TOUCHED.get().filter(|(_, at)| at.elapsed() < GESTURE);
            let from = gesture.map_or_else(|| window.mouse_position(), |(at, _)| at);
            let gesture = gesture.is_some();
            Wave { to, from, gesture }
        }
    };
    WAVE.set(Some(wave));
    Some((wave, t))
}

/// Le rayon au temps `t` : vite, puis de plus en plus lent, jusqu'à dépasser le coin le plus loin. PUR.
fn radius(from: Point<Pixels>, bounds: Bounds<Pixels>, t: f32) -> f32 {
    let across = |at: Pixels, low: Pixels, high: Pixels| f32::from((at - low).abs().max((high - at).abs()));
    let far = across(from.x, bounds.left(), bounds.right()).hypot(across(from.y, bounds.top(), bounds.bottom()));
    far * REACH * (1.0 - (1.0 - t).powi(3))
}

fn disc(from: Point<Pixels>, radius: f32, color: Hsla, window: &mut Window) {
    let side = px(radius * 2.0);
    let boxed = Bounds::new(point(from.x - px(radius), from.y - px(radius)), size(side, side));
    let soft = BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(radius * SOFT),
        spread_radius: px(0.0),
        inset: false,
    };
    window.paint_drop_shadows(boxed, Corners::all(px(radius)), &[soft]);
}

fn layer(paint: impl Fn(Wave, f32, Bounds<Pixels>, &mut Window) + 'static) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            if let Some((wave, t)) = now(window) {
                paint(wave, t, bounds, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn palette_of(skin: Skin) -> theme::Palette {
    if theme::mode() == ThemeMode::Light {
        skin.light()
    } else {
        skin.dark()
    }
}

/// Sous la page : le sol neuf, de l'endroit touché vers les bords.
pub(super) fn ground() -> Option<AnyElement> {
    live::moving().then(|| {
        layer(|wave, t, bounds, window| {
            // Il finit de se confondre avec l'aplat, qui l'a rejoint.
            let ink = palette_of(wave.to).surface_0;
            let color = gpui::Rgba {
                a: (t * 12.0).min(1.0),
                ..ink
            };
            disc(wave.from, radius(wave.from, bounds, t), color.into(), window);
        })
    })
}

/// Sur la page : le souffle de la couleur vive, à poser par-dessus tout ce que la coquille montre d'elle.
pub fn glow() -> Option<AnyElement> {
    live::moving().then(|| {
        layer(|wave, t, bounds, window| {
            if !wave.gesture {
                return;
            }
            let light = usize::from(theme::mode() == ThemeMode::Light);
            let left = (1.0 - t).powi(2) * (t * 14.0).min(1.0);
            let color = gpui::Rgba {
                a: GLOW[light] * left,
                ..wave.to.key(light == 1)
            };
            disc(wave.from, radius(wave.from, bounds, t) * 0.8, color.into(), window);
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaves_from_the_finger_and_covers_the_window() {
        let window = Bounds::new(point(px(0.0), px(0.0)), size(px(1440.0), px(900.0)));
        let corner = point(px(100.0), px(100.0));
        assert_eq!(radius(corner, window, 0.0), 0.0);
        let far = (1340.0f32).hypot(800.0);
        assert!(
            radius(corner, window, 1.0) * (1.0 - SOFT / 2.0) > far,
            "son bord doux aussi a dépassé le coin"
        );
        assert!(radius(corner, window, 0.3) > far * 0.6, "elle part vite");
    }
}
