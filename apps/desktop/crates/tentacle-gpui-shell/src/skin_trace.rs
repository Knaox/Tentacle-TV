//! Ce que COÛTE un changement de couleurs (canal de banc, `skinTrace`) : à chaque image, l'intervalle
//! depuis la précédente et le temps de PROCESSEUR du fil de l'interface (rendu, mise en page, peinture,
//! envoi à la carte). Le second ne dépend pas de ce que font les autres programmes du Mac.
use std::cell::RefCell;
use std::time::Instant;

use serde_json::{Value, json};
use tentacle_gpui_kit::theme;

use crate::frame_trace::{spread, thread_ms};

#[derive(Default)]
struct Trace {
    on: bool,
    last: Option<(Instant, f64)>,
    wall: Vec<f64>,
    cpu: Vec<f64>,
}

thread_local! {
    static TRACE: RefCell<Trace> = RefCell::new(Trace::default());
}

/// Le prochain changement se mesure.
pub(crate) fn start() {
    TRACE.set(Trace {
        on: true,
        ..Trace::default()
    });
}

/// Une image de la racine commence. Inerte hors d'une mesure.
pub(crate) fn frame() {
    TRACE.with_borrow_mut(|trace| {
        if !trace.on {
            return;
        }
        let now = (Instant::now(), thread_ms());
        if let Some((at, cpu)) = trace.last {
            trace.wall.push((now.0 - at).as_secs_f64() * 1000.0);
            trace.cpu.push(now.1 - cpu);
        }
        trace.last = Some(now);
        // La dernière image du passage est comptée : elle repeint tout, elle aussi.
        trace.on = theme::live::moving() || trace.wall.is_empty();
    });
}

pub(crate) fn report() -> Value {
    TRACE.with_borrow(|trace| {
        json!({ "ok": true, "done": !trace.on, "frames": trace.wall.len(),
            "wallMs": spread(&trace.wall), "cpuMs": spread(&trace.cpu) })
    })
}
