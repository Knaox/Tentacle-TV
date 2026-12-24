//! LA VAGUE D'UN TITRE (`.wav`) — la progression d'Octave, comme le ruban est celle d'un film : des bâtonnets
//! de part et d'autre d'une ligne, la part écoutée à la couleur vive, le reste en veilleuse. Un appui saute à
//! l'endroit visé, un glisser suit le pointeur.
//!
//! ⚠️ Un DESSIN propre à chaque titre (tiré de sa clé), pas un relevé de son volume : Jellyfin ne le donne pas.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Canvas, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, SharedString, Stateful, Window, canvas,
    div, fill, point, prelude::*, px, size,
};

use super::fade;
use crate::theme as oc;

/// Une suite déterministe de parts (0 à 1) tirée d'un nom : le même titre a toujours la même vague.
fn drawn(seed: &str) -> impl FnMut() -> f32 {
    let mut state = seed.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    }) | 1;
    move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state >> 8) as f32 / (1_u32 << 24) as f32
    }
}

/// La hauteur (0,08 à 1) du bâtonnet `index` sur `count`. PUR, testé.
fn height_of(index: usize, count: usize, part: f32) -> f32 {
    let at = index as f32;
    let envelope = 0.3 + 0.5 * (at / count as f32 * 3.1).sin() + 0.2 * (at / 5.0).sin();
    (envelope * (0.55 + part * 0.6)).clamp(0.08, 1.0)
}

/// Combien de bâtonnets pour cette largeur : un tous les 4,4 points (6,4 pour une grande vague).
fn count_for(width: f32, tall: bool) -> usize {
    (width / if tall { 6.4 } else { 4.4 }).floor().max(1.0) as usize
}

/// Combien de bâtonnets sont allumés : ce qui décide d'une image de plus quand personne ne regarde l'heure.
pub fn lit(width: f32, tall: bool, ratio: f32) -> usize {
    (count_for(width, tall) as f32 * ratio.clamp(0.0, 1.0)).ceil() as usize
}

/// La vague seule ; `ratio` : la part écoutée. `glow` (0 à 1) : le survol, qui réveille ce qui dort.
fn bars(seed: &str, ratio: f32, glow: f32, measured: Option<Rc<Cell<Option<Bounds<Pixels>>>>>) -> Canvas<()> {
    let seed = seed.to_owned();
    let oc = oc::palette();
    let rest = fade::mix(oc.base.fill_strong, oc.base.text_tertiary, glow * 0.6);
    let past = oc.accent;
    canvas(
        move |bounds, _, _| {
            if let Some(measured) = &measured {
                measured.set(Some(bounds));
            }
        },
        move |bounds, (), window, _| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let count = count_for(width, height > 48.0);
            let step = width / count as f32;
            let thick = (step - 2.0).max(1.5);
            let edge = ratio.clamp(0.0, 1.0) * count as f32;
            let mut part = drawn(&seed);
            for index in 0..count {
                let tall = (height_of(index, count, part()) * height).max(3.0);
                let origin = point(
                    bounds.left() + px(index as f32 * step),
                    bounds.top() + px((height - tall) / 2.0),
                );
                let ink = if (index as f32) < edge { past } else { rest };
                let bar = Bounds::new(origin, size(px(thick), px(tall)));
                window.paint_quad(fill(bar, ink).corner_radii(px(thick / 2.0)));
            }
        },
    )
}

/// Une vague qu'on ne touche pas (la reprise de l'accueil).
pub fn wave(seed: &str, ratio: f32) -> Canvas<()> {
    bars(seed, ratio, 0.0, None).size_full()
}

/// Un horizon de bâtonnets posé au pied de sa boîte (une ambiance).
pub fn skyline(seed: &str, ink: gpui::Rgba) -> Canvas<()> {
    let seed = seed.to_owned();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let count = (width / 8.0).floor().max(1.0) as usize;
            let step = width / count as f32;
            let mut part = drawn(&seed);
            for index in 0..count {
                let tall = height_of(index, count, part()) * height;
                let origin = point(bounds.left() + px(index as f32 * step), bounds.bottom() - px(tall));
                window.paint_quad(fill(Bounds::new(origin, size(px(step - 2.0), px(tall))), ink));
            }
        },
    )
    .size_full()
}

/// La progression d'un titre : `position` et `duration` en millisecondes.
pub fn seek_wave(
    id: &'static str,
    seed: &str,
    (position, duration): (f64, Option<f64>),
    window: &mut Window,
    cx: &App,
) -> Stateful<gpui::Div> {
    let total = duration.unwrap_or(0.0);
    let ratio = if total > 0.0 { (position / total) as f32 } else { 0.0 };
    let key = SharedString::from(id);
    let glow = if total > 0.0 {
        fade::amount(&key, window, cx)
    } else {
        0.0
    };
    let place: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let at = |place: Rc<Cell<Option<Bounds<Pixels>>>>| {
        move |x: Pixels, cx: &mut App| {
            let Some(bounds) = place.get().filter(|bounds| bounds.size.width > px(0.0)) else {
                return;
            };
            let part = (f32::from(x - bounds.left()) / f32::from(bounds.size.width)).clamp(0.0, 1.0);
            crate::player::actions::seek(f64::from(part) * total, cx);
        }
    };
    let (down, drag) = (at(place.clone()), at(place.clone()));
    div()
        .id(id)
        .relative()
        .children(tentacle_gpui_kit::bench::probe(id))
        .size_full()
        .child(bars(seed, ratio, glow, Some(place)).size_full())
        .on_hover(move |hovered, _, cx| fade::hovered(&key, *hovered, cx))
        .when(total > 0.0, |wave| {
            wave.cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                    down(event.position.x, cx);
                })
                .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                    if event.pressed_button == Some(MouseButton::Left) {
                        drag(event.position.x, cx);
                    }
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_titre_garde_sa_vague_et_deux_titres_ont_la_leur() {
        let of = |seed: &str| {
            let mut part = drawn(seed);
            (0..90).map(|i| height_of(i, 90, part())).collect::<Vec<_>>()
        };
        assert_eq!(of("lib:a"), of("lib:a"));
        assert_ne!(of("lib:a"), of("lib:b"));
        assert!(of("lib:a").iter().all(|height| (0.08..=1.0).contains(height)));
    }

    #[test]
    fn la_vague_ne_change_que_batonnet_par_batonnet() {
        assert_eq!(lit(400.0, false, 0.0), 0);
        assert_eq!(lit(400.0, false, 0.502), lit(400.0, false, 0.51));
        assert_eq!(lit(400.0, false, 1.0), 90);
    }
}
