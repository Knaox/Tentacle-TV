//! D'UNE SAISON À L'AUTRE : l'ancienne s'écarte d'un côté en s'éteignant, la nouvelle entre de l'autre, une image après
//! l'autre. Les deux se croisent : la rangée n'est jamais vide.

use std::time::Instant;

use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::spring::slowed;

use super::episodes::EpisodesState;

/// Les images d'une saison entrent en ce temps (secondes), chacune un peu après la précédente.
const TURN: f32 = 0.34;
const STAGGER: f32 = 0.026;
/// D'où viennent les images qui entrent : leur côté, et depuis quand.
#[derive(Clone, Copy)]
pub(super) struct Turn {
    pub side: f32,
    pub since: Instant,
}

impl EpisodesState {
    fn turning(&self, now: Instant) -> Option<(Turn, f32)> {
        let turn = self.turn.filter(|_| !device::reduced_motion())?;
        let age = now.saturating_duration_since(turn.since).as_secs_f32();
        Some((turn, age / slowed()))
    }

    /// La saison d'avant s'en va de l'autre côté, plus vite que la nouvelle n'entre : ce qu'on en voit encore, et de
    /// combien elle s'est écartée. `None` : partie.
    pub fn departure(&self, now: Instant) -> Option<(f32, f32)> {
        const GONE: f32 = 0.2;
        const SLIDE: f32 = 36.0;
        let (turn, age) = self.turning(now)?;
        let level = age / GONE;
        (level < 1.0).then(|| ((1.0 - level) * (1.0 - level), -turn.side * SLIDE * level))
    }

    /// Ce qu'on voit de la carte `order`-ième à l'écran, et de combien elle est encore à côté. Rend aussi si elle bouge.
    pub fn entrance(&self, order: usize, now: Instant) -> (f32, f32, bool) {
        const SLIDE: f32 = 56.0;
        let Some((turn, age)) = self.turning(now) else {
            return (1.0, 0.0, false);
        };
        let level = ((age - STAGGER * order.min(8) as f32) / TURN).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - level).powi(4);
        (eased, turn.side * SLIDE * (1.0 - eased), level < 1.0)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_pictures_come_from_the_side_one_goes_to_and_settle() {
        let start = Instant::now();
        let state = EpisodesState {
            turn: Some(Turn {
                side: 1.0,
                since: start,
            }),
            ..EpisodesState::default()
        };
        let at = |order: usize, ms: u64| state.entrance(order, start + Duration::from_millis(ms));
        assert_eq!(at(0, 0).0, 0.0);
        assert!(at(0, 0).1 > 50.0, "de la droite");
        // L'une après l'autre.
        assert!(at(0, 100).0 > at(3, 100).0);
        for order in [0, 3, 40] {
            assert_eq!(at(order, 700), (1.0, 0.0, false), "{order}");
        }
        assert_eq!(EpisodesState::default().entrance(2, start), (1.0, 0.0, false));
    }

    #[test]
    fn the_season_left_goes_the_other_way_and_is_gone_first() {
        let start = Instant::now();
        let state = EpisodesState {
            turn: Some(Turn {
                side: 1.0,
                since: start,
            }),
            ..EpisodesState::default()
        };
        let at = |ms: u64| state.departure(start + Duration::from_millis(ms));
        assert_eq!(at(0), Some((1.0, 0.0)));
        let (seen, aside) = at(100).unwrap();
        assert!(seen < 0.4 && aside < 0.0);
        assert_eq!(at(210), None);
    }
}
