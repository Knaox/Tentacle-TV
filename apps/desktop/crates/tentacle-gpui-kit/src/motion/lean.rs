//! UNE CARTE SE PENCHE vers le pointeur : elle glisse un peu vers lui, son image reste en retrait derrière son cadre (la
//! vitre d'un cadre qu'on incline), et un reflet passe dessus. Trois places que la scène relit (`mover`) : la carte
//! n'est jamais redessinée, qu'elle suive la main ou qu'elle se redresse.
//!
//! ```ignore
//! lean::card(id, lean::picture(id, image).…child(lean::gloss(id, taille)))          // au rendu
//! .on_mouse_move(|event, window, cx| lean::point(id, cadre, Some(event.position), window, cx))
//! ```
use gpui::{
    App, Bounds, BoxShadow, IntoElement, Pixels, Point, Size, Window, canvas, div, point, prelude::*, px, size,
};

use super::mover::{self, Go, Mover, Pose, mover};
use super::spring::LEANS;
use crate::theme;

/// De combien la carte va vers le pointeur, au plus ; ce que son image en rend.
const TOWARD: (f32, f32) = (5.0, 4.0);
const BEHIND: (f32, f32) = (7.0, 5.0);
/// L'image un peu plus grande que son cadre : ses bords ne se découvrent pas.
const SPARE: f32 = 1.05;
const GLOSS: f32 = 0.16;

fn key(id: &str, part: &str) -> u64 {
    mover::key(("lean", id, part))
}

/// La carte entière.
pub fn card(id: &str, child: impl IntoElement) -> Mover {
    mover(key(id, "card"), child)
}

/// Son image, dans une boîte qui la rogne.
pub fn picture(id: &str, child: impl IntoElement) -> Mover {
    mover(key(id, "picture"), child)
}

/// Le reflet, à poser sur l'image dans la même boîte, SEULEMENT tant que le pointeur est sur la carte.
pub fn gloss(id: &str, card: Size<Pixels>) -> Mover {
    let side = card.width * 0.9;
    let light = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let soft = BoxShadow {
                color: theme::hex_alpha(0xFFFFFF, GLOSS).into(),
                offset: point(px(0.0), px(0.0)),
                blur_radius: side * 0.5,
                spread_radius: -side * 0.25,
                inset: false,
            };
            window.paint_drop_shadows(bounds, gpui::Corners::all(side / 2.0), &[soft]);
        },
    );
    let disc = div()
        .absolute()
        .left((card.width - side) / 2.0)
        .top((card.height - side) / 2.0)
        .size(side)
        .child(light.size_full());
    mover(key(id, "gloss"), disc)
}

/// Le reflet éteint, là où est le pointeur (parts de la carte, depuis son milieu).
fn dark(at: (f32, f32), card: Size<Pixels>) -> Pose {
    Pose {
        x: at.0 * f32::from(card.width),
        y: at.1 * f32::from(card.height),
        ..Pose::born(1.0)
    }
}

/// Où est le pointeur dans la carte, de −0,5 à 0,5. PUR.
fn aim(card: Bounds<Pixels>, at: Point<Pixels>) -> (f32, f32) {
    let part = |at: Pixels, from: Pixels, side: Pixels| {
        (f32::from(at - from) / f32::from(side).max(1.0) - 0.5).clamp(-0.5, 0.5)
    };
    (
        part(at.x, card.left(), card.size.width),
        part(at.y, card.top(), card.size.height),
    )
}

/// Le pointeur est là, sur la carte `frame` ; `None` : il l'a quittée, elle se redresse.
pub fn point_at(id: &str, frame: Bounds<Pixels>, at: Option<Point<Pixels>>, window: &mut Window, cx: &mut App) {
    if cx.reduce_motion() {
        return;
    }
    let how = Go::with(LEANS);
    let (whole, picture, gloss) = (key(id, "card"), key(id, "picture"), key(id, "gloss"));
    let Some(at) = at else {
        mover::go(whole, Pose::REST, how, window, cx);
        mover::go(picture, Pose::REST, how, window, cx);
        mover::go(gloss, dark((0.0, 0.0), size(px(0.0), px(0.0))), how.once(), window, cx);
        return;
    };
    let (x, y) = aim(frame, at);
    let card = Pose::at(x * 2.0 * TOWARD.0, y * 2.0 * TOWARD.1);
    let inside = Pose {
        scale: SPARE,
        ..Pose::at(-x * 2.0 * BEHIND.0, -y * 2.0 * BEHIND.1)
    };
    mover::go(whole, card, how, window, cx);
    mover::go(picture, inside, how, window, cx);
    let lit = Pose {
        opacity: 1.0,
        ..dark((x, y), frame.size)
    };
    mover::go(gloss, lit, how, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leans_as_far_as_the_pointer_is_from_its_middle() {
        let card = Bounds::new(point(px(100.0), px(100.0)), size(px(150.0), px(225.0)));
        assert_eq!(aim(card, card.center()), (0.0, 0.0));
        assert_eq!(aim(card, card.origin), (-0.5, -0.5));
        assert_eq!(
            aim(card, point(px(900.0), px(212.5))),
            (0.5, 0.0),
            "jamais plus loin que son bord"
        );
    }
}
