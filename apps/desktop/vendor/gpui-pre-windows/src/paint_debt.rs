//! TENTACLE (retouche n° 3) — UNE IMAGE QUI ATTEND PASSE DEVANT LE TRAVAIL.
//!
//! Windows ne remet `WM_PAINT` que quand la file de la fenêtre est vide de messages POSTÉS ; les tâches du fil de
//! l'interface en sont un (`WM_GPUI_TASK_DISPATCHED_ON_MAIN_THREAD`). D'origine, une passe de tâches rendait la main
//! après 10 ms : deux images entières perdues à 240 Hz, une et demie à 144 — dès qu'une page reçoit ses données
//! pendant qu'on la fait défiler. Et des réponses qui arrivent une à une rouvraient une passe neuve à chaque message,
//! l'horloge remise à zéro : l'image pouvait attendre bien plus. Les gestes passent aussi devant elle : sous une souris à
//! 1000 Hz ou plus, qui remplit la file plus vite qu'elle ne se vide, rien ne se dessinait tant que la main bougeait.
//! macOS et Linux alternent d'eux-mêmes.
//!
//! La règle : une image attend au plus `patience` pendant que des messages passent, d'une passe à l'autre. Les tâches
//! gardent leur part — la moitié de ce qu'a coûté la dernière image, entre 1 et 10 ms : une page si lourde que chaque
//! image déborde de son intervalle n'affame pas ses propres données.
use std::time::{Duration, Instant};

/// À 240 Hz une image dure 4,2 ms : une milliseconde d'attente la laisse arriver à l'heure.
const SHORTEST: Duration = Duration::from_millis(1);
/// Le budget d'origine d'une passe de tâches (`MAIN_TASK_TIMEOUT`).
const LONGEST: Duration = Duration::from_millis(10);

/// Ce qu'une image attend du fil de l'interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaintDebt {
    waiting_since: Option<Instant>,
    last_cost: Duration,
}

impl PaintDebt {
    fn patience(&self) -> Duration {
        (self.last_cost / 2).clamp(SHORTEST, LONGEST)
    }

    /// Entre deux tâches : `waiting`, une image est demandée. Vrai : elle passe maintenant.
    pub(crate) fn is_due(&mut self, waiting: bool, now: Instant) -> bool {
        if !waiting {
            self.waiting_since = None;
            return false;
        }
        let since = *self.waiting_since.get_or_insert(now);
        now.saturating_duration_since(since) >= self.patience()
    }

    /// L'image est dessinée, elle a coûté `cost`.
    pub(crate) fn paid(&mut self, cost: Duration) {
        self.waiting_since = None;
        self.last_cost = cost;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, micros: u64) -> Instant {
        start + Duration::from_micros(micros)
    }

    #[test]
    fn no_image_waiting_never_interrupts_the_tasks() {
        let (mut debt, start) = (PaintDebt::default(), Instant::now());
        assert!((0..100).all(|step| !debt.is_due(false, at(start, step * 1000))));
    }

    #[test]
    fn a_waiting_image_passes_after_one_millisecond() {
        let (mut debt, start) = (PaintDebt::default(), Instant::now());
        assert!(!debt.is_due(true, start));
        assert!(!debt.is_due(true, at(start, 900)));
        assert!(debt.is_due(true, at(start, 1000)));
    }

    /// Des réponses qui arrivent une à une : chaque passe est courte, l'attente court d'une passe à l'autre.
    #[test]
    fn short_passes_add_up() {
        let (mut debt, start) = (PaintDebt::default(), Instant::now());
        let due = (0..).find(|pass| debt.is_due(true, at(start, pass * 200)));
        assert_eq!(due, Some(5));
    }

    /// Une image de 16 ms laisse 8 ms aux tâches ; une de 60 n'en laisse jamais plus de 10.
    #[test]
    fn a_heavy_page_does_not_starve_its_own_data() {
        let start = Instant::now();
        for (cost, patience) in [(2, 1), (4, 2), (16, 8), (60, 10)] {
            let mut debt = PaintDebt::default();
            debt.paid(Duration::from_millis(cost));
            assert!(!debt.is_due(true, start));
            assert!(!debt.is_due(true, at(start, patience * 1000 - 1)), "{cost}");
            assert!(debt.is_due(true, at(start, patience * 1000)), "{cost}");
        }
    }

    #[test]
    fn a_painted_image_clears_the_wait() {
        let (mut debt, start) = (PaintDebt::default(), Instant::now());
        assert!(!debt.is_due(true, start));
        debt.paid(Duration::from_millis(1));
        assert!(!debt.is_due(true, at(start, 5000)));
        // Dessinée ailleurs (la file s'est vidée d'elle-même) : `waiting` retombe, l'attente aussi.
        assert!(!debt.is_due(false, at(start, 5500)));
        assert!(!debt.is_due(true, at(start, 9000)));
    }
}
