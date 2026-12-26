//! LE DÉBIT d'un transfert, d'après ce qui est VRAIMENT arrivé : les octets reçus sur les quinze dernières
//! secondes. Trop peu de recul, ou plus rien qui arrive : on se tait. Les heures sont celles d'une horloge
//! qui ne recule pas, en millisecondes. PUR.

use std::collections::{HashMap, VecDeque};

const WINDOW_MS: u64 = 15_000;
/// Le recul qu'il faut pour parler, et le silence après lequel on ne sait plus.
const LEAST_MS: u64 = 4_000;
const STALE_MS: u64 = 6_000;

#[derive(Clone, Debug, Default)]
pub struct Rates(HashMap<i64, VecDeque<(u64, i64)>>);

impl Rates {
    /// Un relevé de plus ; un transfert qui a reculé (repris de zéro) recommence.
    pub fn note(&mut self, file_id: i64, bytes: i64, now_ms: u64) {
        let seen = self.0.entry(file_id).or_default();
        if seen.back().is_some_and(|(_, before)| *before > bytes) {
            seen.clear();
        }
        seen.push_back((now_ms, bytes));
        while seen
            .front()
            .is_some_and(|(at, _)| now_ms.saturating_sub(*at) > WINDOW_MS)
        {
            seen.pop_front();
        }
    }

    /// Les octets par seconde.
    pub fn of(&self, file_id: i64, now_ms: u64) -> Option<f64> {
        let seen = self.0.get(&file_id)?;
        let ((from, first), (to, last)) = (*seen.front()?, *seen.back()?);
        let span = to.saturating_sub(from);
        if span < LEAST_MS || now_ms.saturating_sub(to) > STALE_MS || last <= first {
            return None;
        }
        #[allow(clippy::cast_precision_loss)]
        let rate = (last - first) as f64 * 1_000.0 / span as f64;
        // Sous le kibioctet par seconde, le nombre lu serait zéro.
        Some(rate).filter(|rate| *rate >= 1024.0)
    }

    /// Ne garde que les transferts encore là.
    pub fn keep(&mut self, alive: impl Fn(i64) -> bool) {
        self.0.retain(|id, _| alive(*id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_said_only_when_it_is_known() {
        let mut rates = Rates::default();
        rates.note(1, 0, 0);
        assert_eq!(rates.of(1, 0), None);
        for second in 1..=5_u32 {
            rates.note(1, i64::from(second) * 2048, u64::from(second) * 1_000);
        }
        assert_eq!(rates.of(1, 5_000), Some(2048.0));
        rates.note(2, 0, 0);
        rates.note(2, 900, 5_000);
        assert_eq!(rates.of(2, 5_000), None);
        // Plus rien n'arrive : on ne sait plus.
        assert_eq!(rates.of(1, 20_000), None);
        // Reparti de zéro : on recommence.
        rates.note(1, 10, 6_000);
        assert_eq!(rates.of(1, 6_000), None);
        rates.keep(|_| false);
        assert_eq!(rates.of(1, 0), None);
    }
}
