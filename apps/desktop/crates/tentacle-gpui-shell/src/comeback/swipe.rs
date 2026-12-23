//! LE GLISSÉ À DEUX DOIGTS qui ramène en arrière : franchement vers la droite, hors d'une rangée qui
//! défile. Le bouton suit la main ; passé `PULL`, la page d'avant revient, une fois par geste.
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, Axis, Canvas, DispatchPhase, EntityId, ScrollEvent, TouchPhase, canvas, prelude::*};
use tentacle_gpui_kit::wheel::{self, AxisLatch};

use super::{go_back, open_way};

/// La course qui ramène en arrière (points), et le silence qui la remet à zéro.
const PULL: f32 = 260.0;
const REST: Duration = Duration::from_millis(180);

/// Le glissé en cours.
#[derive(Clone, Copy, Default)]
struct Swipe {
    latch: AxisLatch,
    travel: f32,
    /// Le geste a déjà ramené en arrière : son élan ne ramène pas deux fois.
    spent: bool,
    last: Option<Instant>,
}

thread_local! {
    static SWIPE: Cell<Swipe> = Cell::new(Swipe::default());
}

/// La part de la course parcourue (0 à 1).
pub(super) fn pull() -> f32 {
    let swipe = SWIPE.get();
    if swipe.spent {
        0.0
    } else {
        (swipe.travel / PULL).clamp(0.0, 1.0)
    }
}

impl Swipe {
    /// Un cran du geste ; rend `(il est au retour, il vient d'aboutir)`. PUR, testé.
    fn feed(&mut self, dx: f32, dy: f32, phase: TouchPhase, now: Instant) -> (bool, bool) {
        if self.last.is_none_or(|last| now.saturating_duration_since(last) >= REST) {
            *self = Self::default();
        }
        self.last = Some(now);
        if self.latch.feed(dx, dy, phase, now) != Some(Axis::Horizontal) {
            return (false, false);
        }
        if self.spent {
            return (true, false);
        }
        self.travel = (self.travel + dx).max(0.0);
        let done = self.travel >= PULL;
        self.spent = done;
        (true, done)
    }
}

/// Écoute le glissé, avant la page : un geste franchement de côté, hors d'une rangée qui défile, est au
/// retour — la page ne défile pas pendant ce temps. À poser en DERNIER enfant de la racine.
pub(crate) fn swipe_goes_back() -> Canvas<()> {
    canvas(
        |_, _, _| (),
        |_, (), window, _| {
            // Lue ICI : pendant un évènement, aucune vue n'est « courante » (GPUI panique).
            let view = window.current_view();
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || !event.delta.precise() || !open_way(cx) {
                    return;
                }
                if wheel::over_track(event.position) {
                    return;
                }
                let delta = event.delta.pixel_delta(window.line_height());
                let mut swipe = SWIPE.get();
                let before = pull();
                let (ours, done) = swipe.feed(
                    f32::from(delta.x),
                    f32::from(delta.y),
                    event.touch_phase,
                    Instant::now(),
                );
                SWIPE.set(swipe);
                if ours {
                    cx.stop_propagation();
                }
                if done {
                    go_back(cx);
                }
                if pull() != before {
                    follow(view, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Le bouton suit la main, puis revient quand elle s'arrête.
fn follow(view: EntityId, cx: &mut App) {
    cx.notify(view);
    cx.spawn(async move |cx| {
        cx.background_executor().timer(REST).await;
        cx.update(|cx| {
            let swipe = SWIPE.get();
            if swipe.last.is_some_and(|last| last.elapsed() >= REST) && swipe.travel > 0.0 {
                SWIPE.set(Swipe::default());
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOVED: TouchPhase = TouchPhase::Moved;

    #[test]
    fn a_long_swipe_goes_back_once_and_a_vertical_one_never() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut swipe = Swipe::default();
        let mut done = 0;
        for i in 0..20 {
            let (ours, now_done) = swipe.feed(30.0, 1.0, MOVED, at(i * 10));
            assert!(ours);
            done += usize::from(now_done);
        }
        assert_eq!(done, 1, "l'élan ne ramène pas deux fois");
        // Une pause : un geste neuf. Vers le bas, il est à la page.
        assert_eq!(swipe.feed(2.0, -40.0, MOVED, at(900)), (false, false));
        // Vers la gauche : il est de côté, mais ne ramène pas.
        let mut left = Swipe::default();
        assert!((0..20).all(|i| left.feed(-30.0, 0.0, MOVED, at(2000 + i * 10)) == (true, false)));
    }
}
