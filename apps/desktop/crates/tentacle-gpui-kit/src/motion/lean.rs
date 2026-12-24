//! UNE CARTE SE PENCHE vers le pointeur : elle glisse un peu vers lui, et la lumière suit — le bord visé s'éclaire, celui
//! d'en face s'assombrit, comme un cadre qu'on incline. Des places et des opacités que la scène relit (`mover`) : la
//! carte n'est jamais redessinée, qu'elle suive la main ou qu'elle se redresse.
//!
//! ```ignore
//! lean::card(id, carte.children(survolée.then(|| lean::light(id, rayon))))                       // au rendu
//! .on_mouse_move(|event, window, cx| lean::point_at(id, cadre, Some(event.position), window, cx))
//! ```
use gpui::{App, Bounds, Div, IntoElement, Pixels, Point, Window, div, linear_color_stop, linear_gradient, prelude::*};

use super::mover::{self, Go, Mover, Pose, mover};
use super::spring::LEANS;
use crate::theme;

/// De combien la carte va vers le pointeur, au plus : ses boutons se cliquent encore là où on les voit.
const TOWARD: (f32, f32) = (4.0, 3.5);
/// La lumière, et l'ombre d'en face, au plus fort.
const LIGHT: f32 = 0.26;
const SHADE: f32 = 0.34;

/// Les quatre côtés : le nom, l'angle d'un dégradé qui part de lui, et ce qu'on y voit d'après le pointeur.
const SIDES: [(&str, f32, fn((f32, f32)) -> f32); 4] = [
    ("left", 90.0, |(x, _)| -x),
    ("right", 270.0, |(x, _)| x),
    ("top", 180.0, |(_, y)| -y),
    ("bottom", 0.0, |(_, y)| y),
];

fn key(id: &str, part: &str, shade: bool) -> u64 {
    mover::key(("lean", id, part, shade))
}

/// La carte entière.
pub fn card(id: &str, child: impl IntoElement) -> Mover {
    mover(key(id, "card", false), child)
}

/// La lumière et l'ombre, à poser sur l'image d'une carte (coins de `radius`) tant que le pointeur est dessus.
pub fn light(id: &str, radius: Pixels) -> Div {
    let side = |(name, angle, _): (&str, f32, fn((f32, f32)) -> f32), shade: bool| {
        let (ink, most) = if shade { (0x000000, SHADE) } else { (0xFFFFFF, LIGHT) };
        let stop = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(ink, alpha), at);
        let fill =
            div()
                .absolute()
                .inset_0()
                .rounded(radius)
                .bg(linear_gradient(angle, stop(most, 0.0), stop(0.0, 0.7)));
        mover(key(id, name, shade), fill)
    };
    div()
        .absolute()
        .inset_0()
        .children(SIDES.map(|one| side(one, false)))
        .children(SIDES.map(|one| side(one, true)))
}

/// Où est le pointeur dans la carte, de −1 à 1. PUR.
fn aim(card: Bounds<Pixels>, at: Point<Pixels>) -> (f32, f32) {
    let part = |at: Pixels, from: Pixels, side: Pixels| {
        (f32::from(at - from) / f32::from(side).max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0)
    };
    (
        part(at.x, card.left(), card.size.width),
        part(at.y, card.top(), card.size.height),
    )
}

/// Le pointeur est là, sur la carte `frame` ; `None` : il l'a quittée, elle se redresse et la lumière s'en va.
pub fn point_at(id: &str, frame: Bounds<Pixels>, at: Option<Point<Pixels>>, window: &mut Window, cx: &mut App) {
    if cx.reduce_motion() {
        return;
    }
    let how = Go::with(LEANS);
    let aimed = at.map_or((0.0, 0.0), |at| aim(frame, at));
    let to = Pose::at(aimed.0 * TOWARD.0, aimed.1 * TOWARD.1);
    mover::go(key(id, "card", false), to, how, window, cx);
    for (name, _, of) in SIDES {
        for shade in [false, true] {
            let opacity = if shade { -of(aimed) } else { of(aimed) }.max(0.0);
            let key = key(id, name, shade);
            // Jamais encore visée : la lumière part de rien, elle ne surgit pas.
            if at.is_some() && window.scene_move(key).is_none() {
                mover::place(key, Pose::born(1.0), window, cx);
            }
            let to = Pose { opacity, ..Pose::REST };
            // La carte quittée, elle n'a plus de lumière à éteindre.
            let how = if at.is_none() { how.once() } else { how };
            mover::go(key, to, how, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn it_leans_as_far_as_the_pointer_is_from_its_middle() {
        let card = Bounds::new(point(px(100.0), px(100.0)), size(px(150.0), px(225.0)));
        assert_eq!(aim(card, card.center()), (0.0, 0.0));
        assert_eq!(aim(card, card.origin), (-1.0, -1.0));
        assert_eq!(
            aim(card, point(px(900.0), px(212.5))),
            (1.0, 0.0),
            "jamais plus loin que son bord"
        );
    }

    #[test]
    fn the_side_it_leans_to_is_lit_and_the_other_one_shaded() {
        let seen = |at: (f32, f32)| SIDES.map(|(_, _, of)| of(at));
        assert_eq!(seen((1.0, 0.0)), [-1.0, 1.0, 0.0, 0.0]);
        assert_eq!(seen((0.0, -0.5)), [0.0, 0.0, 0.5, -0.5]);
    }
}
