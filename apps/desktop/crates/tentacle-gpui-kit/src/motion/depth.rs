//! LA PROFONDEUR : au défilement, tout n'avance pas à la même vitesse. L'image d'une scène traîne derrière sa page, son
//! titre passe un peu devant. Rien ne se redessine : ce sont deux places que la scène relit (`mover`), et la page défile
//! comme si de rien n'était.
//!
//! ⚠️ Jamais autour d'un bouton : il se cliquerait là où il n'est plus.
use std::cell::{Cell, RefCell};

use gpui::{App, IntoElement, Pixels, SceneMove, Window, point, px};

use super::mover::{self, Mover, mover};
use crate::route;

/// Ce qu'une image garde de la course de sa page ; ce qu'un titre y ajoute.
const FAR: f32 = 0.3;
const AHEAD: f32 = -0.09;
/// Au-delà, la scène est sortie de l'écran.
const DEEPEST: f32 = 1400.0;

thread_local! {
    static SCROLLED: Cell<f32> = const { Cell::new(0.0) };
    /// Les visites dont la table garde les places.
    static VISITS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

fn key(visit: u64, name: &str) -> u64 {
    mover::key(("depth", visit, name))
}

/// L'image de la scène, sans ses voiles : ils finissent avec la page.
pub fn far(child: impl IntoElement, cx: &App) -> Mover {
    mover(key(route::visit_id(cx), "far"), child)
}

/// Le titre de la scène.
pub fn ahead(child: impl IntoElement, cx: &App) -> Mover {
    mover(key(route::visit_id(cx), "ahead"), child)
}

/// Ce que l'image a de retard sur sa page, maintenant : là où un voyage la trouve.
pub fn lag() -> Pixels {
    px(SCROLLED.get() * FAR)
}

/// La racine, à chaque rendu : le défilement de la page affichée.
pub fn advance(top: Pixels, window: &mut Window, cx: &App) {
    let top = if cx.reduce_motion() {
        0.0
    } else {
        f32::from(top).clamp(0.0, DEEPEST)
    };
    let visit = route::visit_id(cx);
    let known = VISITS.with_borrow(|visits| visits.last() == Some(&visit));
    if SCROLLED.replace(top) == top && known {
        return;
    }
    if !known {
        // Une page quittée garde la sienne le temps de partir ; les plus vieilles s'oublient.
        let old = VISITS.with_borrow_mut(|visits| {
            visits.retain(|one| *one != visit);
            visits.push(visit);
            (visits.len() > 3).then(|| visits.remove(0))
        });
        for name in ["far", "ahead"].iter().filter(|_| old.is_some()) {
            window.set_scene_move(key(old.unwrap_or_default(), name), None);
        }
    }
    for (name, share) in [("far", FAR), ("ahead", AHEAD)] {
        let shift = point(px(0.0), px(top * share));
        let at = SceneMove {
            shift,
            ..SceneMove::default()
        };
        window.set_scene_move(key(visit, name), (top > 0.0).then_some(at));
    }
}
