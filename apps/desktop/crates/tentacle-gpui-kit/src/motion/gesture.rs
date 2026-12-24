//! LES PETITS GESTES : le cœur se gonfle, le signet se pose, la coche se trace. Au clic qui ALLUME, jamais à
//! une donnée qui arrive, et jamais quand on éteint : retirer n'est pas une fête, l'icône se vide et c'est tout.
//!
//! Rien à demander : un bouton rond (`IconButton`), les ronds d'une carte, le font d'eux-mêmes quand leur icône
//! est un cœur, un signet ou une coche.
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, ElementId, Entity, Rgba, Window, div, prelude::*, px};

use super::mover::{self, Go, Pose, mover};
use super::spring::TOUCH;
use crate::{Icon, icon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Il gonfle à sa taille.
    Heart,
    /// Il descend à sa place.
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

#[derive(Default)]
struct Told {
    was: Option<bool>,
    armed: Rc<Cell<Option<Instant>>>,
}

/// À appeler au clic, avant le geste lui-même : l'allumage qui suit se jouera.
pub type Arm = Rc<dyn Fn()>;

/// L'icône d'un bouton nommé `id`, de `side` points, à l'encre `ink` ; un cœur, un signet, une coche s'y animent. À appeler
/// au rendu du bouton.
pub fn glyph(
    id: impl Into<ElementId>,
    shape: Icon,
    side: f32,
    ink: Rgba,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Arm) {
    let drawn = icon(shape, px(side), ink).relative();
    match Gesture::of(shape) {
        Some((gesture, on)) => window.with_id(id, |window| played(gesture, on, drawn, side, window, cx)),
        None => (drawn.into_any_element(), Rc::new(|| {})),
    }
}

fn played(
    gesture: Gesture,
    on: bool,
    drawn: impl IntoElement,
    side: f32,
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
    }
    let whole = mover(key, div().child(drawn)).into_any_element();
    (whole, Rc::new(move || armed.set(Some(Instant::now()))))
}

fn play(gesture: Gesture, key: u64, side: f32, window: &mut Window, cx: &mut App) {
    let from = match gesture {
        Gesture::Heart => Pose {
            scale: 0.7,
            ..Pose::REST
        },
        Gesture::Bookmark => Pose {
            y: -side * 0.3,
            ..Pose::born(1.0)
        },
        Gesture::Check => Pose {
            hidden: [0.0, 1.0, 0.0, 0.0],
            ..Pose::REST
        },
    };
    mover::leave_from(key, from, Go::with(TOUCH), window, cx);
}
