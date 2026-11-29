//! Le plafond GÉNÉRIQUE de l'appareil, par extension — le port de
//! `clientFetchQuota.ts` (mobile) et de la coquille du bureau : quoi que
//! l'extension croie de son propre budget, l'appareil n'exécute pas plus de 4
//! requêtes à la fois, 30 par minute, 300 par heure pour elle. Au-delà :
//! `budget`, sans rien envoyer. Pur : l'heure est donnée.

use std::collections::HashMap;

use super::policy::{MAX_PARALLEL, PER_HOUR, PER_MINUTE};

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 3_600_000;

#[derive(Default)]
pub struct ClientFetchQuota {
    starts: HashMap<String, Vec<i64>>,
    running: HashMap<String, usize>,
}

impl ClientFetchQuota {
    /// Une place pour `plugin` à `now_ms` ; faux : refusée (rien n'est compté).
    pub fn take(&mut self, plugin: &str, now_ms: i64) -> bool {
        let recent: Vec<i64> = self
            .starts
            .get(plugin)
            .map(|starts| starts.iter().copied().filter(|at| now_ms - at < HOUR_MS).collect())
            .unwrap_or_default();
        let busy = self.running.get(plugin).copied().unwrap_or(0);
        let last_minute = recent.iter().filter(|at| now_ms - **at < MINUTE_MS).count();
        if busy >= MAX_PARALLEL || recent.len() >= PER_HOUR || last_minute >= PER_MINUTE {
            return false;
        }
        let mut recent = recent;
        recent.push(now_ms);
        self.starts.insert(plugin.to_owned(), recent);
        self.running.insert(plugin.to_owned(), busy + 1);
        true
    }

    /// La place prise par `take` est rendue (une fois par place).
    pub fn release(&mut self, plugin: &str) {
        if let Some(busy) = self.running.get_mut(plugin) {
            *busy = busy.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_at_once_thirty_a_minute_three_hundred_an_hour_per_extension() {
        let mut quota = ClientFetchQuota::default();
        for _ in 0..4 {
            assert!(quota.take("p", 0));
        }
        assert!(!quota.take("p", 0), "cinq à la fois : refusé");
        assert!(quota.take("q", 0), "une autre extension a ses propres places");
        for _ in 0..4 {
            quota.release("p");
        }
        for _ in 0..26 {
            assert!(quota.take("p", 1));
            quota.release("p");
        }
        assert!(!quota.take("p", 2), "trente dans la minute : refusé");
        assert!(quota.take("p", MINUTE_MS), "la minute d'après : permis");
        quota.release("p");
        let mut late = ClientFetchQuota::default();
        for minute in 0..10 {
            for _ in 0..30 {
                assert!(late.take("p", minute * MINUTE_MS));
                late.release("p");
            }
        }
        assert!(!late.take("p", 10 * MINUTE_MS), "trois cents dans l'heure : refusé");
        assert!(late.take("p", HOUR_MS), "une heure après le premier : permis");
    }
}
