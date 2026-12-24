//! Un PARCOURS joué dans l'app, un évènement par image de l'écran, comme une vraie main : la molette, l'élan
//! du pavé tactile, le pointeur qui balaie. Envoyés du dehors, un par un, ils n'arrivent jamais à la cadence
//! de l'écran. Contrat : `apps/desktop/bench/CANAL.md`, `play`.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use gpui::{App, Modifiers, MouseMoveEvent, PlatformInput, Window, point, px};
use serde_json::{Value, json};

use crate::frame_trace;

thread_local! {
    static STEPS: RefCell<VecDeque<Value>> = const { RefCell::new(VecDeque::new()) };
    /// L'image en cours de l'étape en cours.
    static AT: Cell<u32> = const { Cell::new(0) };
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

fn number(step: &Value, name: &str) -> f32 {
    step.get(name).and_then(Value::as_f64).unwrap_or(0.0) as f32
}

/// `play` : joue un parcours, mesuré. `frames` : `"start"` commence une mesure, `"stop"` la finit, sinon ce
/// qu'elle a relevé. `census` : `"ask"` recense la page à sa prochaine image, sinon le rend.
pub(super) fn run(op: &str, request: &Value, window: &mut Window) -> Value {
    let is = |name: &str| request.get(name).and_then(Value::as_bool) == Some(true);
    match op {
        "play" => start(request, window),
        "census" => {
            if is("ask") {
                window.refresh();
            }
            frame_trace::census(is("ask"))
        }
        _ => {
            if is("start") {
                frame_trace::start();
            } else if is("stop") {
                frame_trace::stop();
            }
            let hz = request.get("hz").and_then(Value::as_f64).unwrap_or(120.0);
            let mut answer = frame_trace::report(hz, is("raw"));
            answer["playing"] = json!(RUNNING.get());
            answer
        }
    }
}

fn start(request: &Value, window: &mut Window) -> Value {
    let Some(steps) = request.get("steps").and_then(Value::as_array) else {
        return super::ops::refused("bad_request");
    };
    STEPS.set(steps.iter().cloned().collect());
    AT.set(0);
    frame_trace::start();
    if !RUNNING.replace(true) {
        window.on_next_frame(next);
    }
    json!({ "ok": true })
}

fn next(window: &mut Window, cx: &mut App) {
    let Some(step) = STEPS.with_borrow(|steps| steps.front().cloned()) else {
        RUNNING.set(false);
        frame_trace::stop();
        return;
    };
    let frames = (number(&step, "frames") as u32).max(1);
    let at = AT.get();
    play(&step, at, frames, window, cx);
    if at + 1 >= frames {
        AT.set(0);
        STEPS.with_borrow_mut(VecDeque::pop_front);
    } else {
        AT.set(at + 1);
    }
    window.on_next_frame(next);
}

fn play(step: &Value, at: u32, frames: u32, window: &mut Window, cx: &mut App) {
    let share = at as f32 / (frames - 1).max(1) as f32;
    match step.get("do").and_then(Value::as_str) {
        // Un déplacement par image. `coast` : l'élan d'un pavé tactile, qui s'éteint.
        Some("wheel") => {
            let left = if step.get("coast").and_then(Value::as_bool) == Some(true) {
                (-4.0 * share).exp()
            } else {
                1.0
            };
            let every = (number(step, "every") as u32).max(1);
            if at.is_multiple_of(every) {
                let notch = step.get("notch").and_then(Value::as_bool) == Some(true);
                let delta = (number(step, "dx") * left, number(step, "dy") * left);
                let place = point(px(number(step, "x")), px(number(step, "y")));
                super::pointer::wheel(window, cx, place, delta, notch, (at == 0).then_some("started"));
            }
        }
        // Le pointeur, d'un point à l'autre ; `pressed` : bouton tenu.
        Some("move") => {
            let along = |from: &str, to: &str| {
                let (from, to) = (number(step, from), number(step, to));
                px(from + (to - from) * share)
            };
            let held = step.get("pressed").and_then(Value::as_bool) == Some(true);
            let moved = MouseMoveEvent {
                position: point(along("x", "x1"), along("y", "y1")),
                pressed_button: held.then_some(gpui::MouseButton::Left),
                modifiers: Modifiers::default(),
            };
            window.dispatch_event(PlatformInput::MouseMove(moved), cx);
        }
        // N'importe quelle requête du canal, une fois ; puis on attend.
        Some("ask") if at == 0 => {
            if let Some(request) = step.get("request") {
                let op = request.get("op").and_then(Value::as_str).unwrap_or_default();
                super::ops::act(op, request, window, cx);
            }
        }
        // Rien : on regarde vivre la page.
        _ => {}
    }
}
