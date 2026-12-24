//! LE RUBAN DEVIENT LA BARRE. Le film arrive : l'image fixe se fond dessus, les mots s'en vont, mais le ruban, lui, reste
//! à sa place, à pleine lumière. Ce qu'il avait peint glisse jusqu'à l'instant où l'on en est : c'est maintenant la barre
//! de lecture. Le film avance ; un temps après, elle s'efface — ou passe la main aux commandes, si on les a appelées.

use std::time::Instant;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};
use tentacle_gpui_kit::motion::spring::{Clock, Spring, Sprung};
use tentacle_gpui_kit::{bench, device};

use super::PlayerStage;
use super::wait::smooth;
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{EDGE, INLINE, ROUND, ROW_GAP};
use crate::chrome::{View, chapters};

/// Le glissement jusqu'à la position, sans rebond.
const GLIDE: Spring = Spring::new(0.5, 1.0);
/// Le film avance : elle reste encore ce temps, puis s'efface (secondes).
const HOLD: f32 = 0.7;
const FADE: f32 = 0.36;
/// Le film est arrivé pendant qu'il paraissait : il finit de paraître.
const RISE: f32 = 0.2;

pub(crate) struct Landing {
    clock: Clock,
    place: Sprung,
    seen: f32,
    /// Depuis combien de temps le film avance.
    moving: f32,
}

impl Landing {
    /// Le ruban, tel que l'attente l'a laissé : ce qu'il avait peint, ce qu'on en voyait.
    pub fn from(painted: f32, seen: f32) -> Self {
        Self {
            clock: Clock::new(),
            place: Sprung::at(painted),
            seen,
            moving: 0.0,
        }
    }

    /// Un pas : où finit la part vive, et ce qu'on voit du ruban ; `None` : il s'est effacé.
    pub fn step(&mut self, now: Instant, progress: f32, moves: bool, calm: bool) -> Option<(f32, f32)> {
        let dt = self.clock.tick(now);
        self.place.target = progress.clamp(0.0, 1.0);
        if calm {
            self.place.land();
        } else {
            self.place.step(GLIDE, dt);
        }
        self.seen = (self.seen + dt / RISE).min(1.0);
        if moves {
            self.moving += dt;
        }
        let gone = (self.moving - HOLD) / FADE;
        (gone < 1.0).then(|| (self.place.value.clamp(0.0, 1.0), self.seen * (1.0 - smooth(gone))))
    }
}

impl PlayerStage {
    /// Le ruban de l'attente devenu la barre, tant qu'il se voit.
    pub(super) fn landing_ribbon(
        &mut self,
        view: &View,
        now: Instant,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let moves = (self.playing.as_ref()).is_some_and(|playing| playing.player.read(cx).state().is_playing());
        let landing = self.passage.landing.as_mut()?;
        let Some((progress, seen)) = landing.step(now, view.progress(None), moves, device::reduced_motion()) else {
            self.passage.landing = None;
            return None;
        };
        window.request_animation_frame();
        // Les commandes sont là : leur barre est la même, à la même place, dessous. Elle ne s'efface donc pas devant.
        let width = view.size.width - INLINE * 2.0;
        let bar = timeline(Timeline {
            width,
            progress,
            buffered: 0.0,
            lift: 0.0,
            hover: None,
            frame: None,
            ribbon: self.film.ribbon.clone(),
            notches: chapters::notches(&self.film.chapters, view.duration, f32::from(width)),
            waits: self.stall.light(now),
        });
        Some(
            div()
                .absolute()
                .left(INLINE)
                .right(INLINE)
                .bottom(EDGE + ROUND + ROW_GAP)
                .opacity(seen)
                .child(bar)
                .children(bench::probe("player.landing-ribbon"))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_ribbon_glides_to_where_the_film_is_and_leaves_once_it_moves() {
        let (mut landing, start) = (Landing::from(0.9, 1.0), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        // Tout de suite à sa place, à pleine lumière : rien ne saute.
        let (place, seen) = landing.step(at(0), 0.5, false, false).unwrap();
        assert!((place - 0.9).abs() < 0.02 && seen == 1.0);
        let mut last = place;
        for ms in (16..3_000).step_by(16) {
            let (place, seen) = landing.step(at(ms), 0.5, false, false).unwrap();
            assert!(place <= last + 0.001, "il ne revient pas");
            assert_eq!(seen, 1.0, "le film n'avance pas encore : elle reste");
            last = place;
        }
        assert!((last - 0.5).abs() < 0.01);
        let gone = (3_000..5_000)
            .step_by(16)
            .filter_map(|ms| landing.step(at(ms), 0.5, true, false))
            .count();
        assert!((55..80).contains(&gone), "un peu plus d'une seconde : {gone}");
    }

    #[test]
    fn with_less_motion_it_is_already_there() {
        let mut landing = Landing::from(0.9, 1.0);
        assert_eq!(landing.step(Instant::now(), 0.2, false, true).unwrap().0, 0.2);
    }
}
