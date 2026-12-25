//! LE PÉRIPHÉRIQUE DU FILM NE NAÎT NI NE MEURT PENDANT UN MOUVEMENT (25/12).
//!
//! Le pilote propriétaire de NVIDIA tient un verrou, commun à tout le processus, le temps que mpv crée son périphérique
//! Vulkan — 300 à 600 ms — ou le rende — 100 à 200 ms. Le rendu de GPUI attend ce même verrou : l'image qui s'ouvre à
//! toute la fenêtre, puis celle qui se replie dans la fiche, s'arrêtaient en route. Rien n'évite ce temps (décision de
//! Damien, 02/12 : ni préchauffage, ni périphérique partagé) ; mais il se place quand plus rien ne bouge — l'attente est
//! alors une image fixe, et la page quittée est posée.
//!
//! **Un film ne se fait pas attendre pour autant** : mesuré, tenir l'ouverture jusqu'au bout de l'envol retardait la
//! première image d'un tiers de seconde. `OPENING` est la part de l'envol qui se voit ; sa queue de ressort, non.
//!
//! Ailleurs — macOS, Windows, une autre carte —, rien n'attend.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::AsyncApp;
use tentacle_gpui_kit::page;

/// Le plus long qu'un film attende l'envol de son image.
const OPENING: Duration = Duration::from_millis(240);
/// Le plus long qu'un cœur quitté reste sous la page : cela ne retarde rien, un voyage dure 560 ms avec sa queue.
const PARTING: Duration = Duration::from_millis(700);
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

/// Ce qui bouge encore : un voyage de page, la scène.
#[derive(Clone, Copy, Debug, Default)]
struct Motion {
    page: bool,
    scene: bool,
}

/// Attend encore ? `longest` : pour un voyage ; la scène, elle, a dit son temps. PUR.
fn waits(motion: Motion, waited: Duration, longest: Duration) -> bool {
    motion.scene || motion.page && waited < longest
}

/// Rend la main quand l'image du film est à sa place : son périphérique peut naître.
pub(crate) async fn before_opening(cx: &mut AsyncApp) {
    at_rest(OPENING, cx).await;
}

/// Rend la main quand la page d'arrivée est posée : le périphérique du film quitté peut mourir.
pub(crate) async fn before_parting(cx: &mut AsyncApp) {
    at_rest(PARTING, cx).await;
}

async fn at_rest(longest: Duration, cx: &mut AsyncApp) {
    if !super::options::nvidia_driver() {
        return;
    }
    let since = Instant::now();
    loop {
        let motion = Motion {
            page: cx.update(|cx| page::transition_in_progress(cx)),
            scene: scene_moves(Instant::now()),
        };
        if !waits(motion, since.elapsed(), longest) {
            break;
        }
        cx.background_executor().timer(STEP).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_waits_for_what_is_seen_of_the_flight_and_no_more() {
        let (page, scene) = (
            Motion {
                page: true,
                scene: false,
            },
            Motion {
                page: false,
                scene: true,
            },
        );
        let soon = Duration::from_millis(100);
        assert!(waits(page, soon, OPENING));
        assert!(
            !waits(Motion::default(), soon, OPENING),
            "la page est posée : le film s'ouvre"
        );
        assert!(!waits(page, OPENING, OPENING), "un quart de seconde, jamais plus");
        // Un cœur quitté peut rester : personne ne l'attend.
        assert!(waits(page, Duration::from_millis(560), PARTING) && !waits(page, PARTING, PARTING));
        // D'un épisode au suivant, le fondu va au bout.
        assert!(waits(scene, OPENING, OPENING));
    }

    #[test]
    fn a_scene_on_the_move_says_when_it_rests() {
        assert!(!scene_moves(Instant::now()));
        scene_moves_for(Duration::from_millis(300));
        assert!(scene_moves(Instant::now()));
        assert!(!scene_moves(Instant::now() + Duration::from_millis(301)));
    }
}
