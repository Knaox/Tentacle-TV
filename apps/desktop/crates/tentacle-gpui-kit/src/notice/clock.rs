//! LE TEMPS d'un avis qui part seul : il s'écoule, se suspend sous le pointeur, puis c'est fini. PUR (l'heure est
//! donnée) ; à la source de battre la mesure (`TICK`) et de se redire (`notice::changed`).
use std::time::{Duration, Instant};

/// Un pas du compte à rebours : l'anneau avance d'un point à la fois, sans une image par trame.
pub const TICK: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    total: Duration,
    /// Ce qui s'est écoulé avant `since`.
    spent: Duration,
    /// Depuis quand il court ; `None` : suspendu.
    since: Option<Instant>,
}

impl Clock {
    pub fn new(total: Duration, now: Instant) -> Self {
        Self {
            total,
            spent: Duration::ZERO,
            since: Some(now),
        }
    }

    fn spent(&self, now: Instant) -> Duration {
        self.spent
            + self
                .since
                .map_or(Duration::ZERO, |since| now.saturating_duration_since(since))
    }

    /// On le survole, ou plus.
    pub fn hold(&mut self, held: bool, now: Instant) {
        self.spent = self.spent(now);
        self.since = (!held).then_some(now);
    }

    pub fn over(&self, now: Instant) -> bool {
        self.spent(now) >= self.total
    }

    /// Ce qui reste, de 1 à 0.
    pub fn left(&self, now: Instant) -> f32 {
        let total = self.total.as_secs_f32().max(f32::EPSILON);
        (1.0 - self.spent(now).as_secs_f32() / total).clamp(0.0, 1.0)
    }

    pub fn runs(&self) -> bool {
        self.since.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_clock_waits_and_then_goes_on() {
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        let mut clock = Clock::new(Duration::from_secs(10), start);
        assert!((clock.left(at(4)) - 0.6).abs() < 1e-3);
        clock.hold(true, at(4));
        assert!(!clock.runs() && (clock.left(at(60)) - 0.6).abs() < 1e-3);
        clock.hold(false, at(60));
        assert!(!clock.over(at(65)) && clock.over(at(66)));
    }
}
