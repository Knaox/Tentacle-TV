//! Banc : ce que COÛTE une image de la scène. À chaque rendu, une ligne `frame` dans la trace du lecteur
//! (`TENTACLE_VIDEO_TRACE`) — le temps de PROCESSEUR du fil de l'interface depuis le rendu précédent
//! (mise en page, peinture et envoi à la carte compris), et si les commandes sont à l'écran. Le nombre
//! de lignes par seconde dit aussi ce qui tourne quand rien ne devrait tourner.

use std::cell::Cell;

use crate::video::mpv::trace;

thread_local! {
    static LAST: Cell<Option<f64>> = const { Cell::new(None) };
}

/// Le temps de processeur de CE fil, en millisecondes.
#[cfg(unix)]
fn thread_ms() -> f64 {
    let mut spec = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SÛRETÉ : `spec` est à nous, valide pour la durée de l'appel.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut spec) };
    spec.tv_sec as f64 * 1000.0 + spec.tv_nsec as f64 / 1e6
}

#[cfg(not(unix))]
fn thread_ms() -> f64 {
    0.0
}

pub(super) fn note(controls: bool) {
    if !trace::enabled() {
        return;
    }
    let now = thread_ms();
    if let Some(before) = LAST.replace(Some(now)) {
        trace::line(
            "frame",
            || serde_json::json!({ "cpu": now - before, "controls": controls }),
        );
    }
}
