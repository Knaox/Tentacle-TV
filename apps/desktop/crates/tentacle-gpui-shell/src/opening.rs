//! LA PRISE DE L'OUVERTURE — ce qui se joue par-dessus tout au démarrage (les rideaux de couleurs de la
//! « Mue » : la session `comptes` les dessine, dans un dossier à elle, et les branche ici).
//!
//! Le contrat :
//! - la racine appelle `layer` à CHAQUE rendu, en dernier : ce qu'elle rend couvre toute la fenêtre ;
//! - l'app naît et se dessine DESSOUS, sans rien attendre d'elle : la première image utile n'est pas
//!   retardée d'une milliseconde (`launch_clock`, « première image »). L'ouverture ne charge rien ;
//! - elle finit d'elle-même (`end`), et à la première touche ou au premier clic ; mouvement réduit, elle
//!   ne se joue pas ; un banc et une relance de mise à jour non plus (`begin`).
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Window};

thread_local! {
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Au lancement, juste avant la fenêtre. `wanted` : ce lancement montre-t-il l'ouverture ?
pub(crate) fn begin(wanted: bool) {
    let plays = wanted && !tentacle_gpui_kit::device::reduced_motion();
    STARTED.set(plays.then(Instant::now));
}

/// Depuis quand elle se joue ; `None` : finie, ou jamais jouée.
pub(crate) fn elapsed() -> Option<Duration> {
    STARTED.get().map(|start| start.elapsed())
}

/// Finie (ou passée) : la racine ne la redemande plus.
pub(crate) fn end(cx: &mut App) {
    if STARTED.take().is_some() {
        cx.refresh_windows();
    }
}

/// Son calque, tant qu'elle se joue. Rien n'est branché encore : elle finit aussitôt.
pub(crate) fn layer(_window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    elapsed()?;
    end(cx);
    None
}
