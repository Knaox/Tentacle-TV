//! LE GLISSÉ d'« Affiner » : l'affiche du dessus suit la souris, le tampon de son verdict monte avec la
//! distance, et au lâcher la règle du MOTEUR décide (`SwipeVerdict::from_drag`, `stamp_strength`,
//! `exit_from`) : jugée, elle s'envole hors de la fenêtre pendant que celles de dessous montent d'un rang ;
//! sinon elle revient. Un bouton ou une touche la fait partir de même, de sa place.
//!
//! Écart : GPUI ne fait pas tourner un bloc — ni la carte ni les tampons ne s'inclinent.
use std::time::{Duration, Instant};

use gpui::{
    Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, div, prelude::*, px,
};
use tentacle_client::{DragPoint, SwipeVerdict};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{device, i18n};

use super::RefinePage;

/// L'envol de la carte jugée.
const FLIGHT: Duration = Duration::from_millis(220);

#[derive(Clone, Copy)]
pub(super) struct Drag {
    start: Point<Pixels>,
    offset: (f64, f64),
    /// Le dernier point et son instant : la vitesse au lâcher.
    last: (Point<Pixels>, Instant),
    velocity: (f64, f64),
    /// Le plus grand écart atteint : un appui relâché sans avoir glissé est un CLIC (`open.rs`).
    travel: f64,
}

/// Au-delà, l'appui a glissé : ce n'est plus un clic.
const TAP_SLOP: f64 = 6.0;

#[derive(Clone, Copy)]
pub(super) struct Flight {
    verdict: SwipeVerdict,
    from: (f64, f64),
    to: (f64, f64),
    started: Instant,
}

#[derive(Default)]
pub(super) struct Gesture {
    pub drag: Option<Drag>,
    pub flight: Option<Flight>,
    /// La carte partie, dont la pile n'est pas encore refaite : elle ne reparaît pas à sa place.
    pub gone: Option<String>,
    /// Le geste fait pendant que la pile se refait (`None` au second : annuler) : il part dès qu'elle est là.
    pub next: Option<Option<SwipeVerdict>>,
}

impl RefinePage {
    pub(super) fn drag_start(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.gesture.flight.is_some() {
            return;
        }
        let now = Instant::now();
        self.gesture.drag = Some(Drag {
            start: event.position,
            offset: (0.0, 0.0),
            last: (event.position, now),
            velocity: (0.0, 0.0),
            travel: 0.0,
        });
        cx.notify();
    }

    pub(super) fn drag_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.gesture.drag.as_mut() else { return };
        let now = Instant::now();
        let elapsed = now.duration_since(drag.last.1).as_secs_f64().max(1e-3);
        let delta = event.position - drag.last.0;
        drag.velocity = (
            f64::from(f32::from(delta.x)) / elapsed,
            f64::from(f32::from(delta.y)) / elapsed,
        );
        drag.last = (event.position, now);
        let moved = event.position - drag.start;
        drag.offset = (f64::from(f32::from(moved.x)), f64::from(f32::from(moved.y)));
        drag.travel = drag.travel.max(drag.offset.0.hypot(drag.offset.1));
        cx.notify();
    }

    pub(super) fn drag_end(&mut self, _: &MouseUpEvent, width: f32, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let Some(drag) = self.gesture.drag.take() else { return };
        if drag.travel <= TAP_SLOP {
            self.open_top(window, cx);
            cx.notify();
            return;
        }
        let (dx, dy) = drag.offset;
        let (vx, vy) = drag.velocity;
        if let Some(verdict) = SwipeVerdict::from_drag(dx, dy, vx, vy) {
            self.fly(verdict, (dx, dy), width);
        }
        cx.notify();
    }

    fn fly(&mut self, verdict: SwipeVerdict, from: (f64, f64), width: f32) {
        let to = verdict.exit_from(f64::from(width), DragPoint { x: from.0, y: from.1 });
        self.gesture.flight = Some(Flight {
            verdict,
            from,
            to: (to.x, to.y),
            started: Instant::now(),
        });
    }

    /// Un bouton ou une touche : la carte part de sa place. Une rafale ne s'attend pas elle-même : le verdict
    /// d'avant est rendu aussitôt, celui-ci part dès que la pile est refaite. `None` : annuler — la carte en
    /// l'air revient, sinon le dernier geste se défait.
    pub(crate) fn decide(&mut self, verdict: Option<SwipeVerdict>, window: &gpui::Window, cx: &mut Context<Self>) {
        self.gesture.drag = None;
        cx.notify();
        if let Some(flight) = self.gesture.flight.take() {
            if verdict.is_none() {
                return;
            }
            self.land(flight, cx);
        }
        if self.gesture.gone.is_some() {
            self.gesture.next = Some(verdict);
            return;
        }
        let Some(verdict) = verdict else {
            return self.judge(None, cx);
        };
        if self.visible().next().is_none() {
            return;
        }
        if device::reduced_motion() {
            self.gesture.gone = self.top_key();
            return self.judge(Some(verdict), cx);
        }
        self.fly(verdict, (0.0, 0.0), super::chrome::card_width(window));
    }

    /// La pile est refaite : la carte partie n'est plus à cacher, et le geste fait entre-temps part.
    pub(super) fn settled(&mut self, cx: &mut Context<Self>) {
        self.gesture.gone = None;
        match self.gesture.next.take() {
            Some(Some(verdict)) if !self.deck.queue.is_empty() => self.fly(verdict, (0.0, 0.0), 0.0),
            Some(None) => self.judge(None, cx),
            _ => {}
        }
    }

    /// L'envol fini : la carte ne reparaît plus, son verdict part.
    fn land(&mut self, flight: Flight, cx: &mut Context<Self>) {
        self.gesture.gone = self.top_key();
        self.judge(Some(flight.verdict), cx);
    }

    /// L'avancée de l'envol : celles de dessous montent d'autant.
    pub(super) fn lift(&self) -> f32 {
        self.gesture.flight.map_or(0.0, |flight| {
            theme::ease_out()((flight.started.elapsed().as_secs_f32() / FLIGHT.as_secs_f32()).min(1.0))
        })
    }

    /// Où est la carte du dessus maintenant ; l'envol fini, le verdict part.
    pub(super) fn top_offset(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> (f64, f64) {
        if let Some(flight) = self.gesture.flight {
            let t = (flight.started.elapsed().as_secs_f64() / FLIGHT.as_secs_f64()).min(1.0);
            if t >= 1.0 {
                self.gesture.flight = None;
                self.land(flight, cx);
                return (0.0, 0.0);
            }
            window.request_animation_frame();
            // `ease-in` : la carte part vite.
            let eased = t * t;
            let lerp = |a: f64, b: f64| a + (b - a) * eased;
            return (lerp(flight.from.0, flight.to.0), lerp(flight.from.1, flight.to.1));
        }
        self.gesture.drag.map_or((0.0, 0.0), |drag| drag.offset)
    }
}

/// Un tampon : le verdict en étroite, sur la couleur vive du film, à sa force.
fn stamp(key: &str, strength: f64) -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .top(px(22.0))
        .px(px(14.0))
        .py(px(7.0))
        .rounded(px(12.0))
        .bg(p.accent)
        .font_family(theme::title_family(px(34.0)))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_size(px(34.0))
        .line_height(px(38.0))
        .whitespace_nowrap()
        .text_color(p.on_accent)
        .opacity(strength as f32)
        .child(i18n::tr(key))
}

/// Le tampon du verdict que le déplacement annonce ; du côté d'où l'on vient, pour rester lisible.
pub(super) fn stamps(offset: (f64, f64)) -> Option<Div> {
    let (dx, dy) = offset;
    [
        (SwipeVerdict::Like, "swipe:stampLike", false),
        (SwipeVerdict::Dislike, "swipe:stampNope", true),
        (SwipeVerdict::Superlike, "swipe:stampSuper", false),
        (SwipeVerdict::Skip, "swipe:stampSkip", false),
    ]
    .into_iter()
    .map(|(verdict, key, right)| (verdict.stamp_strength(dx, dy), key, right))
    .find(|(strength, ..)| *strength > 0.0)
    .map(|(strength, key, right)| {
        let stamp = stamp(key, strength);
        if right {
            stamp.right(px(20.0))
        } else {
            stamp.left(px(20.0))
        }
    })
}

/// Les écouteurs du glissé, posés sur toute la page (la souris peut quitter la carte).
pub(super) fn listeners(root: gpui::Stateful<Div>, width: f32, cx: &mut Context<RefinePage>) -> gpui::Stateful<Div> {
    root.on_mouse_move(cx.listener(|page, event: &MouseMoveEvent, _, cx| page.drag_move(event, cx)))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |page, event: &MouseUpEvent, window, cx| page.drag_end(event, width, window, cx)),
        )
}
