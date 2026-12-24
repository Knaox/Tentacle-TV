//! LE RUBAN VIT, discrètement : la première fois qu'on le voit, il se peint de gauche à droite ; sous le pointeur, ses
//! tranches se soulèvent comme les icônes du Dock, et retombent quand il s'en va.
use std::time::Instant;

use gpui::{App, IntoElement, SharedString, Window};
use tentacle_gpui_kit::motion::mover::{self, Go, Pose, mover};
use tentacle_gpui_kit::motion::seen::seen;
use tentacle_gpui_kit::motion::spring::{Clock, PAINTS, Sprung, TOUCH};
use tentacle_gpui_kit::ribbon::Raised;

/// De combien la tranche sous le pointeur monte.
const RISE: f32 = 11.0;

pub(super) struct Rise {
    /// Le pointeur, suivi par un ressort : la vague glisse, elle ne saute pas.
    at: Sprung,
    by: Sprung,
    clock: Option<Clock>,
}

impl Default for Rise {
    fn default() -> Self {
        Self {
            at: Sprung::at(0.0),
            by: Sprung::at(0.0),
            clock: None,
        }
    }
}

impl Rise {
    /// Une image de plus, le pointeur en `hover` ; ne redemande d'image que tant que ça bouge.
    pub fn advance(&mut self, hover: Option<f32>, window: &mut Window, cx: &App) -> Option<Raised> {
        if cx.reduce_motion() {
            return None;
        }
        match hover {
            Some(at) if self.by.value < 0.5 => self.at = Sprung::at(at),
            Some(at) => self.at.target = at,
            None => {}
        }
        self.by.target = if hover.is_some() { RISE } else { 0.0 };
        if self.at.rests(0.0004) && self.by.rests(0.1) {
            self.at.land();
            self.by.land();
            self.clock = None;
        } else {
            let dt = self.clock.get_or_insert_with(Clock::new).tick(Instant::now());
            self.at.step(TOUCH, dt);
            self.by.step(TOUCH, dt);
            window.request_animation_frame();
        }
        Some(Raised {
            at: self.at.value.clamp(0.0, 1.0),
            by: self.by.value,
        })
    }
}

/// Le ruban `ribbon`, qui se peint la première fois qu'on le voit.
pub(super) fn painted(item: &str, ribbon: impl IntoElement) -> impl IntoElement {
    let id = SharedString::from(format!("reel-painted-{item}"));
    let key = mover::key(&id);
    seen(id, (), mover(key, ribbon), move |_, (), window, cx| {
        let from = Pose {
            hidden: [0.0, 1.0, 0.0, 0.0],
            ..Pose::REST
        };
        mover::leave_from(key, from, Go::with(PAINTS), window, cx);
    })
}
