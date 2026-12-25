//! TENTACLE (retouche n° 9) : LA MOLETTE QUI GLISSE.
//!
//! Sous Linux et Windows un cran de souris arrive d'un bloc (`ScrollDelta::Lines`, trois lignes) : la page sautait. Ici
//! il devient une course (`wheel/course.rs`), rendue image par image par un ressort à l'amortissement critique, comme
//! le fait Firefox : elle part et s'arrête en douceur, ne dépasse jamais, et un second cran s'y ajoute sans à-coup.
//! Chaque image reçoit un `ScrollEvent` ordinaire, en LIGNES (une fraction de cran) : tout ce qui sait défiler défile,
//! rien n'est à changer dans une vue. Ce qui COMPTE des crans (un carrousel, une taille) les lit par `wheel_lines`.
//!
//! Direct, comme avant : le pavé tactile (`ScrollDelta::Pixels`), macOS (le système y lisse lui-même), et le mouvement
//! réduit (`App::reduce_motion`).
mod course;

use std::mem::{replace, take};
use std::time::Instant;

use super::Window;
use crate::{App, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point};

/// La course de la molette d'une fenêtre.
#[derive(Default)]
pub(super) struct Wheel {
    course: course::Course,
    /// Une image est déjà demandée pour la suite.
    ticking: bool,
    /// Où le dernier cran a visé : la suite de sa course va au même endroit, même si la main repart.
    aim: Point<Pixels>,
    modifiers: Modifiers,
    /// Les lignes arrivées depuis l'image d'avant ; pendant un évènement de la course, celles qu'il annonce.
    arrived: Point<f32>,
    telling: Option<Point<f32>>,
}

impl Wheel {
    /// Un appui, une touche, le pavé tactile : la page s'arrête net.
    pub(super) fn stop(&mut self) {
        self.course = Default::default();
        self.arrived = Default::default();
    }
}

/// Ce système rend-il ses crans d'un bloc ? macOS lisse et accélère déjà les siens.
fn notches_jump(os: &str) -> bool {
    os != "macos"
}

impl Window {
    /// Le cran part en course ; faux : l'évènement suit son chemin ordinaire.
    pub(super) fn wheel_takes(&mut self, event: &ScrollEvent, cx: &App) -> bool {
        let ScrollDelta::Lines(lines) = event.delta else {
            self.wheel.stop();
            return false;
        };
        if !notches_jump(std::env::consts::OS) || cx.reduce_motion() || event.source != ScrollSource::Pointer {
            return false;
        }
        let wheel = &mut self.wheel;
        wheel.aim = event.position;
        wheel.modifiers = event.modifiers;
        wheel.arrived = point(wheel.arrived.x + lines.x, wheel.arrived.y + lines.y);
        wheel.course.push((lines.x, lines.y), Instant::now());
        self.ask_wheel_step();
        true
    }

    fn ask_wheel_step(&mut self) {
        if !replace(&mut self.wheel.ticking, true) {
            self.on_next_frame(Self::wheel_step);
        }
    }

    fn wheel_step(&mut self, cx: &mut App) {
        self.wheel.ticking = false;
        if !self.wheel.course.moving() {
            return;
        }
        let (x, y) = self.wheel.course.advance(Instant::now());
        if self.wheel.course.moving() {
            self.ask_wheel_step();
        }
        let event = ScrollEvent {
            position: self.wheel.aim,
            delta: ScrollDelta::Lines(point(x, y)),
            modifiers: self.wheel.modifiers,
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        };
        self.wheel.telling = Some(take(&mut self.wheel.arrived));
        // La main a pu repartir : la course vise où le cran est tombé, le survol et le curseur restent sous la main.
        let aimed = self.rendered_frame.hit_test(event.position);
        let hand = replace(&mut self.mouse_position, event.position);
        let hovered = replace(&mut self.mouse_hit_test, aimed);
        cx.propagate_event = true;
        self.default_prevented = false;
        self.dispatch_mouse_event(&event, cx);
        self.mouse_position = hand;
        self.mouse_hit_test = hovered;
        self.wheel.telling = None;
    }

    /// Les LIGNES que la molette vient de donner avec cet évènement, entières : la première image d'un cran les porte
    /// toutes, les suivantes de sa course aucune. Pour ce qui avance d'un cran à la fois ; ce qui défile lit `delta`.
    pub fn wheel_lines(&self, event: &ScrollEvent) -> Point<f32> {
        match event.delta {
            ScrollDelta::Lines(lines) => self.wheel.telling.unwrap_or(lines),
            ScrollDelta::Pixels(_) => Point::default(),
        }
    }
}
