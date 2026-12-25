//! D'AVANCE : ce que la PREMIÈRE lecture du lancement ne paie qu'une fois, hors du fil de l'interface — libmpv lue du
//! disque et, sous Windows, le périphérique graphique de la couche vidéo (`surface/windows_device.rs`). Payé au clic, il
//! tombe en plein mouvement : la page devient le film (260 ms figées, vues dans l'app Windows sous Wine).
//!
//! Partout, dès qu'on vise « Lire » (`session/ahead.rs`). Sous Windows, sans attendre : la bibliothèque y pèse 96 Mo, que
//! l'antivirus relit à la première ouverture, bien plus longtemps qu'un pointeur ne met à cliquer.
use std::time::{Duration, Instant};

use gpui::App;

/// Le premier écran est servi, ses images aussi.
const AFTER_LAUNCH: Duration = Duration::from_secs(3);

/// À jouer hors du fil de l'interface ; sans effet une fois fait.
pub(crate) fn warm() {
    let _ = super::mpv::ffi::api();
    #[cfg(windows)]
    super::surface::warm_device();
}

/// Ce système prépare-t-il sa première lecture dès le lancement ? PUR, testé.
fn without_waiting(os: &str) -> bool {
    os == "windows"
}

pub(crate) fn install(cx: &App) {
    if !without_waiting(std::env::consts::OS) {
        return;
    }
    let executor = cx.background_executor().clone();
    let launch = executor.timer(AFTER_LAUNCH);
    executor
        .spawn(async move {
            launch.await;
            let started = Instant::now();
            warm();
            log::info!(
                "la première lecture est prête d'avance ({} ms)",
                started.elapsed().as_millis()
            );
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::without_waiting;

    /// Ailleurs, la mémoire de qui ne lit rien ne bouge pas.
    #[test]
    fn only_windows_prepares_a_playback_nobody_asked_for() {
        assert!(without_waiting("windows"));
        assert!(!without_waiting("linux") && !without_waiting("macos"));
    }
}
