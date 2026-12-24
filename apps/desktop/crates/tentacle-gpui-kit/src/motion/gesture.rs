//! LES PETITS GESTES : le cœur éclate, le signet tombe à sa place, la coche se trace. Au clic qui ALLUME, jamais à
//! une donnée qui arrive, et jamais quand on éteint : retirer n'est pas une fête, l'icône se vide et c'est tout.
//!
//! Rien à demander : un bouton rond (`IconButton`), les ronds d'une carte, le font d'eux-mêmes quand leur icône
//! est un cœur, un signet ou une coche.
use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Div, ElementId, Entity, Rgba, Task, Window, div, prelude::*, px};

use super::mover::{self, Go, Pose, mover};
use super::spring::{BOUNCE, BURST, slowed};
use crate::{Icon, icon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Il gonfle et éclate.
    Heart,
    /// Il tombe et rebondit.
    Bookmark,
    /// Elle se trace, de gauche à droite.
    Check,
}

impl Gesture {
    /// Le geste de cette icône, et si elle est allumée (pleine) ; `None` : elle n'en a pas.
    pub fn of(icon: Icon) -> Option<(Self, bool)> {
        match icon {
            Icon::Heart => Some((Self::Heart, false)),
            Icon::HeartFill => Some((Self::Heart, true)),
            Icon::BookmarkSimple => Some((Self::Bookmark, false)),
            Icon::BookmarkSimpleFill => Some((Self::Bookmark, true)),
            Icon::CheckCircle => Some((Self::Check, false)),
            Icon::CheckCircleFill => Some((Self::Check, true)),
            _ => None,
        }
    }
}

/// Un clic compte pour l'allumage qui le suit de si près.
const ARMED: Duration = Duration::from_millis(1200);
const LASTS: Duration = Duration::from_millis(700);
const SPARKS: usize = 8;

#[derive(Default)]
struct Told {
    was: Option<bool>,
    armed: Rc<Cell<Option<Instant>>>,
    bursting: bool,
    ends: Option<Task<()>>,
}

/// À appeler au clic, avant le geste lui-même : l'allumage qui suit se jouera.
pub type Arm = Rc<dyn Fn()>;

/// L'icône d'un bouton nommé `id`, de `side` points, à l'encre `ink` ; un cœur, un signet, une coche s'y animent, leurs
/// éclats en `sparks`. À appeler au rendu du bouton.
pub fn glyph(
    id: impl Into<ElementId>,
    shape: Icon,
    side: f32,
    (ink, sparks): (Rgba, Rgba),
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Arm) {
    let drawn = icon(shape, px(side), ink).relative();
    match Gesture::of(shape) {
        Some((gesture, on)) => window.with_id(id, |window| played(gesture, on, drawn, (side, sparks), window, cx)),
        None => (drawn.into_any_element(), Rc::new(|| {})),
    }
}

fn played(
    gesture: Gesture,
    on: bool,
    drawn: impl IntoElement,
    (side, ink): (f32, Rgba),
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Arm) {
    let told: Entity<Told> = window.keep_entity("gesture", cx, Told::default);
    let key = mover::key(("gesture", told.entity_id()));
    let armed = told.read(cx).armed.clone();
    let clicked = armed.get().is_some_and(|at| at.elapsed() < ARMED);
    let lights = told.update(cx, |told, _| told.was.replace(on) == Some(false) && on && clicked);
    if lights && !cx.reduce_motion() {
        armed.set(None);
        play(gesture, key, side, window, cx);
        let view = window.current_view();
        let ends = window.spawn(cx, {
            let told = told.downgrade();
            async move |cx| {
                cx.background_executor().timer(LASTS.mul_f32(slowed())).await;
                let _ = cx.update(|window, cx| {
                    (0..=SPARKS).for_each(|at| mover::forget(mover::key((key, at)), window, cx));
                    let _ = told.update(cx, |told, _| told.bursting = false);
                    cx.notify(view);
                });
            }
        });
        told.update(cx, |told, _| (told.bursting, told.ends) = (true, Some(ends)));
    }
    let sparks = told.read(cx).bursting.then(|| burst(gesture, key, side, ink));
    let whole = div()
        .relative()
        .children(sparks)
        .child(mover(key, div().child(drawn)))
        .into_any_element();
    (whole, Rc::new(move || armed.set(Some(Instant::now()))))
}

/// L'anneau, et les éclats du cœur, posés au milieu de l'icône.
fn burst(gesture: Gesture, key: u64, side: f32, ink: Rgba) -> Div {
    let dot = |size: f32| {
        div()
            .absolute()
            .left(px((side - size) / 2.0))
            .top(px((side - size) / 2.0))
            .size(px(size))
            .rounded_full()
    };
    let ring = mover(mover::key((key, SPARKS)), dot(side * 2.0).border_2().border_color(ink));
    let count = if gesture == Gesture::Heart { SPARKS } else { 0 };
    let sparks = (0..count).map(|at| {
        let size = if at % 2 == 0 { side * 0.24 } else { side * 0.16 };
        mover(mover::key((key, at)), dot(size).bg(ink))
    });
    div().absolute().inset_0().child(ring).children(sparks)
}

fn play(gesture: Gesture, key: u64, side: f32, window: &mut Window, cx: &mut App) {
    let from = match gesture {
        Gesture::Heart => Pose {
            scale: 0.3,
            ..Pose::REST
        },
        Gesture::Bookmark => Pose {
            y: -side * 0.95,
            ..Pose::born(1.0)
        },
        Gesture::Check => Pose {
            hidden: [0.0, 1.0, 0.0, 0.0],
            ..Pose::REST
        },
    };
    mover::leave_from(key, from, Go::with(BOUNCE), window, cx);
    // L'anneau part quand le geste touche au but : le cœur s'ouvre, le signet se pose, la coche finit.
    let lands = if gesture == Gesture::Heart { 0 } else { 110 };
    let after = Duration::from_millis(lands).mul_f32(slowed());
    let ring = mover::key((key, SPARKS));
    mover::place(
        ring,
        Pose {
            opacity: 0.8,
            scale: 0.25,
            ..Pose::REST
        },
        window,
        cx,
    );
    mover::go(ring, Pose::born(1.25), Go::with(BURST).after(after), window, cx);
    if gesture == Gesture::Heart {
        for at in 0..SPARKS {
            let angle = TAU * (at as f32 + 0.5) / SPARKS as f32;
            let far = side * if at % 2 == 0 { 1.45 } else { 1.05 };
            let to = Pose {
                x: angle.cos() * far,
                y: angle.sin() * far,
                ..Pose::born(0.3)
            };
            mover::go(mover::key((key, at)), to, Go::with(BURST), window, cx);
        }
    }
}
