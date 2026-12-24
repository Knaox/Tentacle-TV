//! LE DÉBIT d'un transfert et le temps qu'il lui reste, d'après ce qui est VRAIMENT arrivé : les octets
//! reçus sur les quinze dernières secondes. Trop peu de recul, ou plus rien qui arrive : on se tait.
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use tentacle_gpui_kit::{i18n, t};

const WINDOW: Duration = Duration::from_secs(15);
/// Le recul qu'il faut pour parler, et le silence après lequel on ne sait plus.
const LEAST: Duration = Duration::from_secs(4);
const STALE: Duration = Duration::from_secs(6);

#[derive(Default)]
pub struct Rates(HashMap<i64, VecDeque<(Instant, i64)>>);

impl Rates {
    /// Un relevé de plus ; un transfert qui a reculé (repris de zéro) recommence.
    pub fn note(&mut self, file_id: i64, bytes: i64, now: Instant) {
        let seen = self.0.entry(file_id).or_default();
        if seen.back().is_some_and(|(_, before)| *before > bytes) {
            seen.clear();
        }
        seen.push_back((now, bytes));
        while seen.front().is_some_and(|(at, _)| now.duration_since(*at) > WINDOW) {
            seen.pop_front();
        }
    }

    /// Les octets par seconde.
    pub fn of(&self, file_id: i64, now: Instant) -> Option<f64> {
        let seen = self.0.get(&file_id)?;
        let ((from, first), (to, last)) = (*seen.front()?, *seen.back()?);
        let span = to.duration_since(from);
        if span < LEAST || now.duration_since(to) > STALE || last <= first {
            return None;
        }
        // Sous le kibioctet par seconde, le nombre lu serait zéro.
        Some((last - first) as f64 / span.as_secs_f64()).filter(|rate| *rate >= 1024.0)
    }

    /// Ne garde que les transferts encore là.
    pub fn keep(&mut self, alive: impl Fn(i64) -> bool) {
        self.0.retain(|id, _| alive(*id));
    }
}

/// « 6 min restantes ». PUR.
pub fn left_label(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round() as u32;
    match minutes {
        0 => i18n::tr("downloads:timeLeftSeconds"),
        1..=59 => t!("downloads:timeLeftMinutes", minutes = minutes),
        _ => t!(
            "downloads:timeLeftHours",
            hours = minutes / 60,
            minutes = format!("{:02}", minutes % 60)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_said_only_when_it_is_known() {
        let (start, second) = (Instant::now(), Duration::from_secs(1));
        let mut rates = Rates::default();
        rates.note(1, 0, start);
        assert_eq!(rates.of(1, start), None);
        for n in 1..=5 {
            rates.note(1, i64::from(n) * 2048, start + second * n);
        }
        assert_eq!(rates.of(1, start + second * 5), Some(2048.0));
        rates.note(2, 0, start);
        rates.note(2, 900, start + second * 5);
        assert_eq!(rates.of(2, start + second * 5), None);
        // Plus rien n'arrive : on ne sait plus.
        assert_eq!(rates.of(1, start + second * 20), None);
        // Reparti de zéro : on recommence.
        rates.note(1, 10, start + second * 6);
        assert_eq!(rates.of(1, start + second * 6), None);
        rates.keep(|_| false);
        assert_eq!(rates.of(1, start), None);
    }
    #[test]
    fn the_time_left_is_rounded_to_what_one_reads() {
        assert!(left_label(360.0).starts_with('6'));
        assert!(left_label(3_720.0).contains("02"));
        assert!(!left_label(12.0).contains('0'));
    }
}
