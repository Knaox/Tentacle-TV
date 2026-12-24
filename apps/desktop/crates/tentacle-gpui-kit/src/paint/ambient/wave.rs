//! LA LUMIÈRE VOYAGE : quand les couleurs changent, la neuve se RÉPAND depuis l'endroit touché, comme une onde, au lieu
//! de monter partout à la fois :
//! - sous la page, le sol neuf, un disque au bord très doux qui recouvre l'ancien en s'élargissant (`ground`) ;
//! - sur elle, le FRONT de l'onde, un anneau de la couleur vive qui s'éteint en avançant (`front`) — seulement pour un
//!   geste : un simple survol n'éclaire pas la page. Un anneau, jamais un disque : il ne voile rien derrière lui.
//!
//! Deux petites textures calculées une fois par onde, que la carte graphique étire : un flou de cette taille, calculé
//! par elle à chaque image, lui coûtait 5 ms.
//!
//! Elle suit le passage des couleurs (`theme::live`), donc ne redemande aucune image, et s'interrompt avec lui : un
//! autre titre choisi en route repart de l'endroit neuf. Mouvement réduit : il n'y a pas de passage, donc pas d'onde.
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, Pixels, Point, RenderImage, Rgba, Window, canvas, div, point, prelude::*, px, size,
};

use super::field::dither;
use crate::images::render_image_from_bgra;
use crate::theme::{self, Skin, ThemeMode, live};

/// Un geste compte pour le changement de couleurs qui le suit de si près (l'image d'un titre peut se faire attendre).
const GESTURE: Duration = Duration::from_millis(1500);
/// Ce que le disque doit dépasser pour que son bord doux ait quitté la fenêtre.
const REACH: f32 = 1.75;
/// La force du front, au départ : en sombre, en clair.
const FRONT: [f32; 2] = [0.42, 0.34];
/// Le côté des textures.
const SIDE: u32 = 192;

struct Wave {
    to: Skin,
    from: Point<Pixels>,
    ground: Arc<RenderImage>,
    /// Le front, pour un geste.
    front: Option<Arc<RenderImage>>,
}

thread_local! {
    static TOUCHED: Cell<Option<(Point<Pixels>, Instant)>> = const { Cell::new(None) };
    static WAVE: RefCell<Option<Wave>> = const { RefCell::new(None) };
}

/// Un appui, où qu'il soit : la coquille le dit.
pub fn touched(at: Point<Pixels>) {
    TOUCHED.set(Some((at, Instant::now())));
}

/// Ce qu'on voit du disque à `r` de son milieu (1 : son bord). PUR.
fn disc(r: f32) -> f32 {
    smooth((1.0 - r) / 0.45)
}

/// De même du front : rien au milieu, sa crête près du bord, qui tombe plus vite qu'elle n'est montée. PUR.
fn ring(r: f32) -> f32 {
    smooth((r - 0.5) / 0.36).min(smooth((1.0 - r) / 0.14)).powf(1.4)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn texture(color: Rgba, shape: fn(f32) -> f32) -> Option<Arc<RenderImage>> {
    let middle = (SIDE as f32 - 1.0) / 2.0;
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for row in 0..SIDE {
        for column in 0..SIDE {
            let r = (row as f32 - middle).hypot(column as f32 - middle) / middle;
            let alpha = shape(r) * 255.0;
            let grain = if alpha > 0.5 && alpha < 254.5 {
                dither(column, row) * 2.0
            } else {
                0.0
            };
            let alpha = (alpha + grain).round().clamp(0.0, 255.0) as u8;
            pixels.extend_from_slice(&[byte(color.b), byte(color.g), byte(color.r), alpha]);
        }
    }
    render_image_from_bgra(SIDE, SIDE, pixels)
}

/// Une image de plus : l'onde du passage en cours naît, ou s'efface avec lui. Une fois par rendu de la racine.
pub(super) fn advance(window: &mut Window, cx: &mut App) {
    let heading = live::heading();
    let same = |wave: &Wave| heading.is_some_and(|(to, _)| wave.to == to);
    let old = WAVE.with_borrow_mut(|wave| wave.take_if(|wave| !same(wave)));
    if let Some(old) = old {
        for image in [Some(old.ground), old.front].into_iter().flatten() {
            cx.drop_image(image, Some(window));
        }
    }
    let Some((to, _)) = heading.filter(|_| WAVE.with_borrow(Option::is_none)) else {
        return;
    };
    let gesture = TOUCHED.get().filter(|(_, at)| at.elapsed() < GESTURE);
    let light = theme::mode() == ThemeMode::Light;
    let palette = if light { to.light() } else { to.dark() };
    let Some(ground) = texture(palette.surface_0, disc) else {
        return;
    };
    let wave = Wave {
        to,
        from: gesture.map_or_else(|| window.mouse_position(), |(at, _)| at),
        ground,
        front: gesture.and_then(|_| texture(to.key(light), ring)),
    };
    WAVE.set(Some(wave));
}

/// Le rayon au temps `t` : vite, puis de plus en plus lent, jusqu'à dépasser le coin le plus loin. PUR.
fn radius(from: Point<Pixels>, bounds: Bounds<Pixels>, t: f32) -> f32 {
    let across = |at: Pixels, low: Pixels, high: Pixels| f32::from((at - low).abs().max((high - at).abs()));
    let far = across(from.x, bounds.left(), bounds.right()).hypot(across(from.y, bounds.top(), bounds.bottom()));
    far * REACH * (1.0 - (1.0 - t).powi(3))
}

/// Une texture de l'onde, centrée d'où elle part, à cette opacité.
fn layer(image: Arc<RenderImage>, from: Point<Pixels>, t: f32, opacity: f32) -> AnyElement {
    let paint = move |bounds, (), window: &mut Window, _: &mut App| {
        let radius = px(radius(from, bounds, t));
        let whole = Bounds::new(
            point(from.x - radius, from.y - radius),
            size(radius * 2.0, radius * 2.0),
        );
        let _ = window.paint_image_through(bounds, whole, image, 0);
    };
    div()
        .absolute()
        .inset_0()
        .opacity(opacity)
        .child(canvas(|_, _, _| (), paint).size_full())
        .into_any_element()
}

/// Sous la page : le sol neuf, de l'endroit touché vers les bords. Il finit de se confondre avec l'aplat, qui l'a rejoint.
pub(super) fn ground() -> Option<AnyElement> {
    let (_, t) = live::heading()?;
    let (image, from) = WAVE.with_borrow(|wave| wave.as_ref().map(|wave| (wave.ground.clone(), wave.from)))?;
    Some(layer(image, from, t, 1.0))
}

/// Sur la page : le front de l'onde, à poser par-dessus tout ce que la coquille montre d'elle.
pub fn front() -> Option<AnyElement> {
    let (_, t) = live::heading()?;
    let (image, from) =
        WAVE.with_borrow(|wave| wave.as_ref().and_then(|wave| Some((wave.front.clone()?, wave.from))))?;
    let light = usize::from(theme::mode() == ThemeMode::Light);
    let left = FRONT[light] * (1.0 - t).powf(1.6);
    (left > 0.004).then(|| layer(image, from, t, left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_veils_nothing_behind_it() {
        assert_eq!((ring(0.0), ring(0.5), ring(1.0)), (0.0, 0.0, 0.0));
        assert!(ring(0.86) > 0.95);
        assert_eq!((disc(0.0), disc(0.5), disc(1.0)), (1.0, 1.0, 0.0));
    }

    #[test]
    fn it_leaves_from_the_finger_and_covers_the_window() {
        let window = Bounds::new(point(px(0.0), px(0.0)), size(px(1440.0), px(900.0)));
        let corner = point(px(100.0), px(100.0));
        assert_eq!(radius(corner, window, 0.0), 0.0);
        let far = (1340.0f32).hypot(800.0);
        let edge = radius(corner, window, 1.0) * 0.55;
        assert!(edge >= far * 0.95, "son bord doux aussi a quitté la fenêtre");
        assert!(radius(corner, window, 0.3) > far * 0.6, "elle part vite");
    }
}
