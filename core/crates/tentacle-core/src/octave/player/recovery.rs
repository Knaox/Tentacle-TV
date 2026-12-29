//! UN TITRE QUI S'INTERROMPT AU MILIEU — flux rompu, trame illisible, fichier tronqué — ne s'arrête pas et ne passe pas au
//! suivant : il se reprend là où il en était. Si l'arrêt revient au même endroit (un défaut DANS le fichier), la reprise
//! saute de plus en plus loin, au-delà de la zone abîmée : un blanc bref plutôt qu'un titre perdu. Portage de
//! `packages/shared/src/octave/engine/midTrackRecovery.ts`, que le web applique encore chez lui. PUR.

/// Une interruption à moins de tant de la durée annoncée est la vraie fin du titre.
const MARGIN_MS: f64 = 2_000.0;
/// Le saut de la n-ième reprise d'affilée : la position même (un flux rompu), puis au-delà d'une zone abîmée. Ensuite, on
/// renonce.
const SKIPS_MS: [f64; 3] = [0.0, 1_000.0, 6_000.0];
/// La lecture a avancé de tant depuis la dernière reprise : un défaut plus loin a de nouveau ses reprises.
const PROGRESS_MS: f64 = 10_000.0;

/// Le titre est-il allé au bout ? Durée inconnue : on ne sait pas, donc non.
pub fn at_its_end(position_ms: f64, duration_ms: Option<f64>) -> bool {
    duration_ms.is_some_and(|duration| duration > MARGIN_MS && position_ms >= duration - MARGIN_MS)
}

/// Les reprises d'un titre : la dernière position JOUÉE et leur compte, remis à zéro par un autre titre ou un progrès net.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recovery {
    key: String,
    tries: usize,
    last_ms: Option<f64>,
    resumed_at: Option<f64>,
}

impl Recovery {
    /// Le titre joue, à cette position.
    pub fn played(&mut self, track_key: &str, position_ms: f64) {
        self.follow(track_key);
        if position_ms.is_nan() || position_ms <= 0.0 {
            return;
        }
        self.last_ms = Some(position_ms);
        if self.resumed_at.is_some_and(|at| position_ms - at >= PROGRESS_MS) {
            self.tries = 0;
            self.resumed_at = None;
        }
    }

    /// Le titre s'est tu à `position_ms`, tel que le lecteur l'a vu en dernier. Où le reprendre (la reprise est comptée), ou
    /// rien : vraie fin, durée inconnue, rien joué encore, ou reprises épuisées.
    pub fn take(&mut self, track_key: &str, position_ms: f64, duration_ms: Option<f64>) -> Option<f64> {
        self.follow(track_key);
        self.last_ms?;
        self.played(track_key, position_ms);
        let end = duration_ms.filter(|duration| *duration > 0.0)? - MARGIN_MS;
        let position = self.last_ms.filter(|position| *position < end)?;
        let at = (position + SKIPS_MS.get(self.tries)?).min(end);
        self.tries += 1;
        self.last_ms = Some(at);
        self.resumed_at = Some(at);
        Some(at)
    }

    /// Un défaut déjà rencontré au même endroit : sa source est redemandée, elle a pu périmer.
    pub fn insists(&self) -> bool {
        self.tries > 1
    }

    /// Un titre lancé ou déplacé par quelqu'un : tout repart de zéro.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn follow(&mut self, track_key: &str) {
        if track_key != self.key {
            *self = Self {
                key: track_key.to_owned(),
                ..Self::default()
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Recovery, at_its_end};

    const LONG: Option<f64> = Some(180_000.0);

    fn playing(position_ms: f64) -> Recovery {
        let mut recovery = Recovery::default();
        recovery.played("a", position_ms);
        recovery
    }

    #[test]
    fn it_resumes_there_then_further_then_gives_up() {
        let mut recovery = playing(60_000.0);
        assert_eq!(recovery.take("a", 60_000.0, LONG), Some(60_000.0), "un flux rompu");
        assert!(!recovery.insists());
        assert_eq!(recovery.take("a", 60_000.0, LONG), Some(61_000.0), "une trame abîmée");
        assert!(recovery.insists());
        assert_eq!(recovery.take("a", 61_000.0, LONG), Some(67_000.0));
        assert_eq!(recovery.take("a", 67_000.0, LONG), None, "trois fois, pas quatre");
    }

    #[test]
    fn ten_seconds_further_it_has_its_tries_again() {
        let mut recovery = playing(60_000.0);
        recovery.take("a", 60_000.0, LONG);
        recovery.played("a", 69_999.0);
        assert_eq!(
            recovery.take("a", 69_999.0, LONG),
            Some(70_999.0),
            "pas encore dix secondes"
        );
        recovery.played("a", 81_000.0);
        assert_eq!(recovery.take("a", 81_000.0, LONG), Some(81_000.0));
    }

    #[test]
    fn a_real_end_is_an_end() {
        assert_eq!(playing(178_500.0).take("a", 178_500.0, LONG), None);
        assert_eq!(playing(60_000.0).take("a", 60_000.0, None), None, "durée inconnue");
        assert_eq!(
            Recovery::default().take("a", 60_000.0, LONG),
            None,
            "il n'a jamais sonné : rien à reprendre"
        );
        assert_eq!(
            playing(178_500.0).take("b", 1.0, LONG),
            None,
            "les reprises d'un titre ne valent pas pour un autre"
        );
    }

    #[test]
    fn the_last_two_seconds_are_the_end() {
        assert!(at_its_end(178_000.0, LONG) && !at_its_end(177_999.0, LONG));
        assert!(!at_its_end(60_000.0, None) && !at_its_end(500.0, Some(1_000.0)));
    }

    /// La position dite pendant l'écoute a jusqu'à cinq secondes de retard, app derrière : celle de l'arrêt fait foi.
    #[test]
    fn where_it_stopped_wins_over_the_last_position_told() {
        assert_eq!(playing(60_000.0).take("a", 64_200.0, LONG), Some(64_200.0));
        assert_eq!(
            playing(60_000.0).take("a", 0.0, LONG),
            Some(60_000.0),
            "le lecteur ne sait plus"
        );
    }
}
