//! Ce qui JOUE dans l'app, dit par la zone qui joue : la coquille s'en sert pour ne rien
//! interrompre — l'avis d'une mise à jour attend la fin d'une lecture (`update-overlay.js` ›
//! `isBusy` : le lecteur vidéo, OU une musique d'Octave qui joue).
//!
//! ```ignore
//! playback::set_music_playing(cx, état == Lecture || état == Mise_en_mémoire); // `octave`
//! playback::set_player_controls_visible(cx, visibles); // le lecteur ; le chat de Watch Together suit
//! ```
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

mod controls_hold;
pub mod evening;
mod farewell;
pub mod system_media;
mod up_next;
pub use controls_hold::{controls_hide_wait, note_controls_activity, report_controls_hold};
pub use farewell::{Farewell, close_for_exit, has_last_words, on_app_leaving};
pub use up_next::{INK, IVORY, UpNextCard, countdown_fill, up_next_card};

use gpui::App;

static MUSIC: AtomicBool = AtomicBool::new(false);
static PLAYER_CONTROLS: AtomicBool = AtomicBool::new(true);
static MUSIC_LISTENER: OnceLock<fn(&mut App, bool)> = OnceLock::new();
static FILM_OPEN: OnceLock<fn(&mut App) -> bool> = OnceLock::new();

/// Une musique joue (ou se charge pour jouer) ; faux à la pause, à l'arrêt, à la fin.
pub fn set_music_playing(cx: &mut App, playing: bool) {
    if MUSIC.swap(playing, Ordering::Relaxed) != playing {
        if let Some(listener) = MUSIC_LISTENER.get() {
            listener(cx, playing);
        }
        cx.refresh_windows();
    }
}

/// Ce qui suit la musique, à chaque bascule — posé une fois, par le lecteur : le système ne
/// s'endort pas en pleine écoute (M-4 ; la zone musique ne dépend pas du lecteur pour autant).
pub fn on_music_playing(listener: fn(&mut App, bool)) {
    let _ = MUSIC_LISTENER.set(listener);
}

/// Qui sait si un film est ouvert — posé une fois, par le lecteur.
pub fn plug_film_open(asked: fn(&mut App) -> bool) {
    let _ = FILM_OPEN.set(asked);
}

/// Un film est ouvert : à l'écran, ou en incrustation pendant qu'on parcourt l'app.
pub fn film_open(cx: &mut App) -> bool {
    FILM_OPEN.get().is_some_and(|asked| asked(cx))
}

pub fn music_playing() -> bool {
    MUSIC.load(Ordering::Relaxed)
}

/// Les commandes du lecteur paraissent (vrai) ou se sont retirées (faux) — dit par le lecteur à chaque
/// bascule, remis à vrai quand la lecture se ferme. Sur `/watch/*`, le chat de Watch Together s'efface
/// et revient avec elles (`ChatOverlay.tsx` › `useReportPlayerOverlay` de CEF).
pub fn set_player_controls_visible(cx: &mut App, visible: bool) {
    if PLAYER_CONTROLS.swap(visible, Ordering::Relaxed) != visible {
        cx.refresh_windows();
    }
}

pub fn player_controls_visible() -> bool {
    PLAYER_CONTROLS.load(Ordering::Relaxed)
}
