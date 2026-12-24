//! UN MOBILE : un élément qui porte une clé, et qu'on envoie quelque part — décalé, à une autre échelle, fondu,
//! découvert en partie — SANS que rien ne se reconstruise, ni lui, ni sa page (`vendor/gpui-pre`, retouche n° 6 : sa
//! place se lit quand il entre dans la scène, même rejoué du cache). C'est la voie de tout ce qui bouge DANS une page.
//!
//! ```ignore
//! mover(key(("grid", id)), card)                                             // au rendu
//! mover::leave_from(key, Pose { x: dx, y: dy, ..Pose::REST }, Go::with(FLIGHT), window, cx);  // il part de là, il se pose
//! mover::go(key, Pose { scale: 1.04, ..Pose::REST }, Go::with(TOUCH), window, cx);            // il va là et y reste
//! ```
//! - Des ressorts : une cible qui change en route repart d'où il est, avec sa vitesse. Un second geste gagne toujours.
//! - La souris le trouve là où il est POSÉ : ce qui vole vers sa place s'y clique déjà.
//! - Arrivé chez lui, il sort de la table : au repos, rien ne tourne et rien ne reste.
//! - Mouvement réduit : jamais de déplacement ni d'échelle, un fondu court quand il paraît ou s'en va.
//! - Un verre natif suit avec une image de retard : `Go::glassy()` lui laisse son habit tant que ça bouge.
//! - ⚠️ Un `deferred(…)` se peint après l'arbre, donc hors de lui.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use gpui::{App, Global, Window, WindowId};

use super::spring::{Clock, Spring};

mod element;
mod pose;

pub use element::{Mover, mover};
use pose::{EDGE_BOTTOM, EDGE_TOP, Moving, X, Y};
pub use pose::{Go, Pose};

/// La clé d'un mobile, d'après ce qui le nomme (son lieu, son titre).
pub fn key(of: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    hasher.finish()
}

/// Le mouvement réduit : le temps d'un fondu.
const PLAIN: Spring = Spring::new(0.16, 1.0);

/// Les mobiles d'une fenêtre.
#[derive(Default)]
struct Movers {
    all: HashMap<u64, Moving>,
    clock: Option<Clock>,
}

#[derive(Default)]
struct Everywhere(HashMap<WindowId, Movers>);

impl Global for Everywhere {}

/// Il va là, depuis où il est, et y reste.
pub fn go(key: u64, to: Pose, how: Go, window: &mut Window, cx: &mut App) {
    start(key, None, to, how, window, cx);
}

/// Il se montre à `from`, et rentre chez lui.
pub fn leave_from(key: u64, from: Pose, how: Go, window: &mut Window, cx: &mut App) {
    start(key, Some(from), Pose::REST, how, window, cx);
}

/// Sa place a changé de `(dx, dy)` (de la neuve à l'ancienne) : il part d'où l'œil le voit, son élan gardé, et rejoint
/// la neuve.
pub fn resettle(key: u64, (dx, dy): (f32, f32), how: Go, window: &mut Window, cx: &mut App) {
    rebase(key, &[(X, dx), (Y, dy)], how, window, cx);
}

/// De même pour une pastille qui a changé de ligne, `away` fois sa hauteur plus bas (négatif : plus haut) qu'elle
/// n'est : ses deux bords partent de là, chacun à son ressort (`Go::trailing`).
pub fn restretch(key: u64, away: f32, how: Go, window: &mut Window, cx: &mut App) {
    rebase(key, &[(EDGE_TOP, away), (EDGE_BOTTOM, -away)], how, window, cx);
}

/// Il part d'où il est, décalé d'autant, avec son élan, et rentre chez lui.
fn rebase(key: u64, by: &[(usize, f32)], how: Go, window: &mut Window, cx: &mut App) {
    if cx.reduce_motion() {
        return start(key, Some(Pose::born(1.0)), Pose::REST, how, window, cx);
    }
    let known = movers(window, cx).all.remove(&key);
    let mut moving = known.unwrap_or_else(|| Moving::at(Pose::REST, how));
    for (part, by) in by {
        moving.parts[*part].value += by;
    }
    moving.head_to(Pose::REST, how);
    launch(key, moving, window, cx);
}

/// Il se montre là tout de suite, sans mouvement.
pub fn place(key: u64, at: Pose, window: &mut Window, cx: &mut App) {
    let moving = Moving::at(at, Go::with(PLAIN));
    window.set_scene_move(key, moving.shown());
    if at == Pose::REST {
        movers(window, cx).all.remove(&key);
    } else {
        movers(window, cx).all.insert(key, moving);
    }
    window.redraw_scene();
}

/// Il n'existe plus.
pub fn forget(key: u64, window: &mut Window, cx: &mut App) {
    movers(window, cx).all.remove(&key);
    window.set_scene_move(key, None);
}

/// Est-il en route ?
pub fn moves(key: u64, window: &Window, cx: &App) -> bool {
    let movers = cx.try_global::<Everywhere>();
    let movers = movers.and_then(|all| all.0.get(&window.window_handle().window_id()));
    movers.is_some_and(|movers| (movers.all.get(&key)).is_some_and(Moving::is_going))
}

fn movers<'a>(window: &Window, cx: &'a mut App) -> &'a mut Movers {
    let id = window.window_handle().window_id();
    cx.default_global::<Everywhere>().0.entry(id).or_default()
}

fn start(key: u64, from: Option<Pose>, to: Pose, mut how: Go, window: &mut Window, cx: &mut App) {
    let (mut from, mut to) = (from, to);
    if cx.reduce_motion() {
        // Un fondu, ni place ni échelle : ce qui était visible l'est encore, à sa place d'arrivée.
        let still = |pose: Pose| Pose {
            opacity: pose.opacity,
            ..Pose::REST
        };
        (from, to, how) = (from.map(still), still(to), Go::with(PLAIN));
    }
    let known = movers(window, cx).all.remove(&key);
    let mut moving = match (from, known) {
        (Some(from), _) => Moving::at(from, how),
        (None, Some(known)) => known,
        (None, None) => Moving::at(Pose::REST, how),
    };
    moving.head_to(to, how);
    launch(key, moving, window, cx);
}

fn launch(key: u64, moving: Moving, window: &mut Window, cx: &mut App) {
    window.set_scene_move(key, moving.shown());
    let movers = movers(window, cx);
    movers.all.insert(key, moving);
    if movers.clock.is_none() {
        movers.clock = Some(Clock::new());
        window.on_next_frame(step);
    }
    window.redraw_scene();
}

/// Une image : tous avancent du même pas, puis la scène se remontre.
fn step(window: &mut Window, cx: &mut App) {
    let movers = movers(window, cx);
    let Some(clock) = &mut movers.clock else { return };
    let dt = clock.tick(Instant::now());
    let mut running = false;
    let mut shown = Vec::with_capacity(movers.all.len());
    movers.all.retain(|key, moving| {
        if !moving.is_going() {
            return true;
        }
        let going = moving.step(dt);
        running |= going;
        let stays = going || (moving.target() != Pose::REST && !moving.how.once);
        shown.push((*key, moving.shown().filter(|_| stays)));
        stays
    });
    if !running {
        movers.clock = None;
    }
    for (key, at) in shown {
        window.set_scene_move(key, at);
    }
    window.redraw_scene();
    if running {
        window.on_next_frame(step);
    }
}

#[cfg(test)]
mod tests;
