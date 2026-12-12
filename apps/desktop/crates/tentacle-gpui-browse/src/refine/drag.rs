//! LE GLISSÉ d'« Affiner » (`SwipeCard.tsx`, `SwipeStamps.tsx`) : la carte du dessus suit la souris,
//! les tampons (« J'aime », « Non merci », « Coup de cœur », « Passer ») montent avec la distance, et
//! au lâcher le verdict du MOTEUR décide (`SwipeVerdict::from_drag`, `stamp_strength`, `exit_from`) :
//! jugée, la carte s'envole hors de la fenêtre (220 ms) puis le verdict part ; sinon elle revient.
//!
//! Écart : GPUI ne fait pas tourner un bloc — ni la carte ni les tampons ne s'inclinent.
use std::time::{Duration, Instant};

use gpui::{
    Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, div, prelude::*, px,
};
use tentacle_client::{DragPoint, SwipeVerdict};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};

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
}

impl RefinePage {
    pub(super) fn drag_start(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.gesture.flight.is_some() || self.info_open {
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
            let to = verdict.exit_from(f64::from(width), DragPoint { x: dx, y: dy });
            self.gesture.flight = Some(Flight {
                verdict,
                from: (dx, dy),
                to: (to.x, to.y),
                started: Instant::now(),
            });
        }
        cx.notify();
    }

    /// Où est la carte du dessus maintenant ; l'envol fini, le verdict part.
    pub(super) fn top_offset(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> (f64, f64) {
        if let Some(flight) = self.gesture.flight {
            let t = (flight.started.elapsed().as_secs_f64() / FLIGHT.as_secs_f64()).min(1.0);
            if t >= 1.0 {
                self.gesture.flight = None;
                self.judge(Some(flight.verdict), cx);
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

/// Un tampon (`SwipeStamps` : 3 de bordure, fond noir à 55 %, capitales grasses), à sa force.
fn stamp(key: &str, ink: u32, strength: f64) -> Div {
    let color = theme::hex(ink);
    div()
        .absolute()
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(12.0))
        .border(px(3.0))
        .border_color(color)
        .bg(theme::hex_alpha(0x000000, 0.55))
        .text_size(px(20.0))
        .font_weight(WEIGHT_BOLD)
        .text_color(color)
        .opacity(strength as f32)
        .child(tentacle_gpui_kit::components::spaced(
            i18n::tr(key).to_uppercase(),
            0.05,
        ))
}

/// Les quatre tampons de la carte du dessus, selon son déplacement.
pub(super) fn stamps(offset: (f64, f64)) -> Option<Div> {
    let (dx, dy) = offset;
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    let force = |verdict: SwipeVerdict| verdict.stamp_strength(dx, dy);
    Some(
        div()
            .absolute()
            .inset_0()
            .child(
                stamp("swipe:stampLike", 0x6EE7B7, force(SwipeVerdict::Like))
                    .left(px(24.0))
                    .top(px(32.0)),
            )
            .child(
                stamp("swipe:stampNope", 0xFDA4AF, force(SwipeVerdict::Dislike))
                    .right(px(24.0))
                    .top(px(32.0)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(160.0))
                    .flex()
                    .justify_center()
                    .child(stamp("swipe:stampSuper", 0xF5D0FE, force(SwipeVerdict::Superlike)).relative()),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(32.0))
                    .flex()
                    .justify_center()
                    .child(stamp("swipe:stampSkip", 0xF1F5F9, force(SwipeVerdict::Skip)).relative()),
            ),
    )
}

/// Les écouteurs du glissé, posés sur toute la page (la souris peut quitter la carte).
pub(super) fn listeners(root: gpui::Stateful<Div>, width: f32, cx: &mut Context<RefinePage>) -> gpui::Stateful<Div> {
    root.on_mouse_move(cx.listener(|page, event: &MouseMoveEvent, _, cx| page.drag_move(event, cx)))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |page, event: &MouseUpEvent, window, cx| page.drag_end(event, width, window, cx)),
        )
}
