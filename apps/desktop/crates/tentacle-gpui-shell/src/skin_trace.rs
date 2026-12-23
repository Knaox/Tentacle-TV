//! Ce que COÛTE un changement de couleurs (canal de banc, `skinTrace`) : à chaque image, l'intervalle
//! depuis la précédente et le temps de PROCESSEUR du fil de l'interface (rendu, mise en page, peinture,
//! envoi à la carte). Le second ne dépend pas de ce que font les autres programmes du Mac.
use std::cell::RefCell;
use std::time::Instant;

use serde_json::{Value, json};
use tentacle_gpui_kit::theme;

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

/// Le temps de processeur de CE fil, en millisecondes.
#[cfg(unix)]
pub(crate) fn thread_ms() -> f64 {
    let mut spec = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SÛRETÉ : `spec` est à nous, valide pour la durée de l'appel.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut spec) };
    spec.tv_sec as f64 * 1000.0 + spec.tv_nsec as f64 / 1e6
}

#[cfg(not(unix))]
pub(crate) fn thread_ms() -> f64 {
    0.0
}

/// Le prochain changement se mesure.
pub(crate) fn start() {
    TRACE.set(Trace {
        on: true,
        ..Trace::default()
    });
}

/// Une image de la racine commence. Inerte hors d'une mesure (celle-ci, ou une navigation).
pub(crate) fn frame() {
    crate::nav_clock::frame();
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

fn spread(values: &[f64]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |share: f64| {
        let index = ((sorted.len() as f64 - 1.0) * share).round() as usize;
        sorted.get(index).map(|ms| (ms * 100.0).round() / 100.0)
    };
    json!({ "median": at(0.5), "p95": at(0.95), "max": at(1.0) })
}

pub(crate) fn report() -> Value {
    TRACE.with_borrow(|trace| {
        json!({ "ok": true, "done": !trace.on, "frames": trace.wall.len(),
            "wallMs": spread(&trace.wall), "cpuMs": spread(&trace.cpu) })
    })
}
