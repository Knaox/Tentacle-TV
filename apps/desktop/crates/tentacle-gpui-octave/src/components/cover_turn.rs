//! D'UNE POCHETTE À L'AUTRE : la neuve se fond SUR celle d'avant, qui reste dessous le temps qu'elle arrive. Une pochette
//! a une adresse par TITRE, même quand l'album ne change pas : sans cela, chaque titre éteignait la pochette et la
//! rallumait (25/12).
use std::time::{Duration, Instant};

use gpui::{App, EntityId, Pixels, Window, size};
use tentacle_gpui_kit::images;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose};
use tentacle_gpui_kit::motion::spring::SLIDE;

use crate::components::artwork::thumb_address;
use crate::data::art;

/// Le fondu est fini : celle d'avant ne se dessine plus.
const DONE: Duration = Duration::from_millis(600);
const UNSEEN: Pose = Pose::born(1.0);

pub struct CoverTurn {
    key: u64,
    now: Option<String>,
    before: Option<String>,
    /// La neuve est décodée, depuis cet instant.
    loaded: Option<Instant>,
}

/// Où en est la pochette demandée.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Still,
    /// Une autre est demandée, celle d'avant tient sa place.
    Waits,
    /// La neuve est là : elle se fond dessus.
    Fades,
}

impl CoverTurn {
    pub fn new(owner: EntityId, name: &str) -> Self {
        Self {
            key: mover::key(("cover", owner, name)),
            now: None,
            before: None,
            loaded: None,
        }
    }

    /// La clé de celle du dessus.
    pub fn key(&self) -> u64 {
        self.key
    }

    /// Celle d'avant, tant qu'on la voit.
    pub fn before(&self) -> Option<&str> {
        self.before.as_deref()
    }

    /// La première vient de paraître, ou se lit encore : sa vignette, déjà là, tient la place dessous.
    pub fn is_young(&self) -> bool {
        self.now.is_some() && self.before.is_none() && self.loaded.is_none_or(|at| at.elapsed() < DONE)
    }

    /// Celle qu'on montre à cette image. PUR, l'horloge et l'état de l'image donnés.
    fn step(&mut self, url: Option<&str>, ready: bool, now: Instant) -> Step {
        let mut step = Step::Still;
        if self.now.as_deref() != url {
            let left = std::mem::replace(&mut self.now, url.map(str::to_owned));
            // Une pochette jamais vue ne laisse rien dessous : la dernière qu'on a vue y reste.
            if self.loaded.take().is_some() {
                self.before = left;
            }
            if self.before.is_some() {
                step = Step::Waits;
            }
        }
        if ready && self.loaded.is_none() {
            self.loaded = Some(now);
            if self.before.is_some() {
                step = Step::Fades;
            }
        }
        if self.loaded.is_some_and(|at| now.saturating_duration_since(at) >= DONE) {
            self.before = None;
        }
        step
    }

    /// Au rendu : `side` points, en vignette de liste ou en grand.
    pub fn follow(&mut self, url: Option<&str>, side: Pixels, thumb: bool, window: &mut Window, cx: &mut App) {
        let ready = match url {
            None => true,
            Some(url) => decoded(url, side, thumb, window, cx),
        };
        match self.step(url, ready, Instant::now()) {
            Step::Still => {}
            Step::Waits => mover::place(self.key, UNSEEN, window, cx),
            Step::Fades => mover::leave_from(self.key, UNSEEN, Go::with(SLIDE), window, cx),
        }
    }
}

/// L'adresse que la pochette demande, décodée à cette taille ? (Un échec n'attend plus : son repli se montre.)
fn decoded(url: &str, side: Pixels, thumb: bool, window: &Window, cx: &mut App) -> bool {
    let url = if thumb { thumb_address(url) } else { url.to_owned() };
    art::resolve(&url, cx).is_some_and(|shown| images::decoded(&shown, size(side, side), false, window, cx).is_some())
}

/// La pochette du titre SUIVANT, prête d'avance : elle prendra sa place sans attendre.
pub fn warm(url: &str, side: Pixels, thumb: bool, window: &Window, cx: &mut App) {
    let url = if thumb { thumb_address(url) } else { url.to_owned() };
    if let Some(shown) = art::resolve(&url, cx)
        && images::decoded(&shown, size(side, side), false, window, cx).is_none()
    {
        images::warm_at(&shown, size(side, side), window.scale_factor(), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn() -> CoverTurn {
        CoverTurn {
            key: 1,
            now: None,
            before: None,
            loaded: None,
        }
    }

    #[test]
    fn the_first_cover_replaces_nothing() {
        let (mut turn, t0) = (turn(), Instant::now());
        assert!(!turn.is_young(), "rien à montrer");
        assert_eq!(turn.step(Some("a"), false, t0), Step::Still);
        assert!(turn.is_young(), "sa vignette tient la place");
        assert_eq!(turn.step(Some("a"), true, t0), Step::Still);
        assert_eq!(turn.before(), None);
    }

    #[test]
    fn the_one_before_stays_until_the_next_has_faded_in() {
        let (mut turn, t0) = (turn(), Instant::now());
        turn.step(Some("a"), true, t0);
        assert_eq!(turn.step(Some("b"), false, t0), Step::Waits);
        assert_eq!(turn.before(), Some("a"));
        // Un troisième titre demandé avant que le deuxième n'ait paru : c'est toujours le premier qu'on voit.
        assert_eq!(turn.step(Some("c"), false, t0), Step::Waits);
        assert_eq!(turn.before(), Some("a"));
        assert_eq!(turn.step(Some("c"), true, t0), Step::Fades);
        assert_eq!(turn.step(Some("c"), true, t0 + DONE / 2), Step::Still);
        assert_eq!(turn.before(), Some("a"));
        turn.step(Some("c"), true, t0 + DONE);
        assert_eq!(turn.before(), None);
    }

    #[test]
    fn a_cover_already_there_fades_at_once() {
        let (mut turn, t0) = (turn(), Instant::now());
        turn.step(Some("a"), true, t0);
        assert_eq!(turn.step(Some("b"), true, t0), Step::Fades);
        // Un titre sans pochette : son repli se fond de même.
        assert_eq!(turn.step(None, true, t0), Step::Fades);
        assert_eq!(turn.before(), Some("b"));
    }
}
