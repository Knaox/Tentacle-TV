//! LE PÉRIPHÉRIQUE DU FILM NE NAÎT NI NE MEURT PENDANT UN MOUVEMENT (25/12).
//!
//! Le pilote propriétaire de NVIDIA tient un verrou, commun à tout le processus, le temps que mpv crée son périphérique
//! Vulkan — 300 à 600 ms — ou le rende — 100 à 200 ms. Le rendu de GPUI attend ce même verrou : l'image qui s'ouvre à
//! toute la fenêtre, puis celle qui se replie dans la fiche, s'arrêtaient en route. Rien n'évite ce temps (décision de
//! Damien, 02/12 : ni préchauffage, ni périphérique partagé) ; mais il se place quand plus rien ne bouge — l'attente est
//! alors une image fixe, et la page quittée est posée.
//!
//! Ailleurs — macOS, Windows, une autre carte —, rien n'attend.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::AsyncApp;
use tentacle_gpui_kit::page;

/// Un voyage dure 360 à 420 ms ; un voyage qui ne finit pas ne retient pas un film.
const LONGEST: Duration = Duration::from_millis(600);
const STEP: Duration = Duration::from_millis(8);

thread_local! {
    /// La SCÈNE bouge jusque-là, sans voyage de page : un épisode se fond dans le suivant.
    static SCENE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// La scène se met en mouvement pour ce temps.
pub(crate) fn scene_moves_for(span: Duration) {
    SCENE.set(Some(Instant::now() + span));
}

fn scene_moves(now: Instant) -> bool {
    SCENE.get().is_some_and(|until| now < until)
}

/// Attend encore ? PUR.
fn waits(held: bool, moving: bool, waited: Duration) -> bool {
    held && moving && waited < LONGEST
}

/// Rend la main quand la page ne bouge plus.
pub(crate) async fn page_at_rest(cx: &mut AsyncApp) {
    let held = super::options::nvidia_driver();
    let since = Instant::now();
    loop {
        let moving = cx.update(|cx| page::transition_in_progress(cx)) || scene_moves(Instant::now());
        if !waits(held, moving, since.elapsed()) {
            break;
        }
        cx.background_executor().timer(STEP).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_on_the_move_under_that_driver_is_waited_for() {
        let soon = Duration::from_millis(100);
        assert!(waits(true, true, soon));
        assert!(!waits(true, false, soon), "la page est posée : le film s'ouvre");
        assert!(!waits(false, true, soon), "un autre pilote ne retient rien");
        assert!(!waits(true, true, LONGEST), "jamais plus que cela");
    }

    #[test]
    fn a_scene_on_the_move_says_when_it_rests() {
        assert!(!scene_moves(Instant::now()));
        scene_moves_for(Duration::from_millis(300));
        assert!(scene_moves(Instant::now()));
        assert!(!scene_moves(Instant::now() + Duration::from_millis(301)));
    }
}
