//! Les règles PURES du pilote de transfert : que faire du corps d'une réponse, quand
//! rapporter les octets. Testées seules.

use std::time::{Duration, Instant};

/// Au plus quatre rapports d'octets par seconde et par fichier (comme le mobile).
pub const BYTES_REPORT_EVERY: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyPlan {
    /// Écrire le corps dans le `.part` : à la suite (reprise acceptée) ou depuis zéro.
    Write { append: bool },
    /// Rien à écrire : le statut va au moteur tel quel (`done { status }`), qui décide
    /// (relance, refus, préparation en cours du serveur — 503 + `Retry-After`).
    Skip,
}

/// Que faire du corps : un 206 sur une reprise continue le fichier ; un 200 alors
/// qu'une reprise était demandée (plage ignorée) repart de zéro — le bureau sait
/// tronquer, contrairement au téléchargeur d'Android (`range-ignored`).
pub fn body_plan(status: u16, resume_from: i64) -> BodyPlan {
    match status {
        206 if resume_from > 0 => BodyPlan::Write { append: true },
        200..=299 => BodyPlan::Write { append: false },
        _ => BodyPlan::Skip,
    }
}

/// Le total attendu du fichier entier, d'après la longueur annoncée.
pub fn expected_total(plan: BodyPlan, resume_from: i64, content_length: Option<u64>) -> Option<i64> {
    let length = i64::try_from(content_length?).ok()?;
    match plan {
        BodyPlan::Write { append: true } => Some(resume_from + length),
        BodyPlan::Write { append: false } => Some(length),
        BodyPlan::Skip => None,
    }
}

/// L'étrangleur des rapports d'octets.
#[derive(Default)]
pub struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    pub fn due(&mut self, now: Instant) -> bool {
        if self
            .last
            .is_some_and(|last| now.duration_since(last) < BYTES_REPORT_EVERY)
        {
            return false;
        }
        self.last = Some(now);
        true
    }
}

/// Un échec du disque : plein, ou autre.
pub fn disk_full(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::StorageFull || error.raw_os_error() == Some(28)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans() {
        assert_eq!(body_plan(206, 100), BodyPlan::Write { append: true });
        assert_eq!(body_plan(200, 100), BodyPlan::Write { append: false });
        assert_eq!(body_plan(200, 0), BodyPlan::Write { append: false });
        assert_eq!(body_plan(503, 0), BodyPlan::Skip);
        assert_eq!(body_plan(401, 100), BodyPlan::Skip);
        assert_eq!(
            expected_total(BodyPlan::Write { append: true }, 100, Some(50)),
            Some(150)
        );
        assert_eq!(
            expected_total(BodyPlan::Write { append: false }, 100, Some(50)),
            Some(50)
        );
        assert_eq!(expected_total(BodyPlan::Skip, 0, Some(50)), None);
    }

    #[test]
    fn four_reports_a_second_at_most() {
        let mut throttle = Throttle::default();
        let start = Instant::now();
        assert!(throttle.due(start));
        assert!(!throttle.due(start + Duration::from_millis(100)));
        assert!(throttle.due(start + Duration::from_millis(260)));
    }
}
