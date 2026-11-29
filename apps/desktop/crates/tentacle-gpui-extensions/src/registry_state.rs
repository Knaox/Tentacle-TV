//! L'ÉTAT de la lecture du registre des pages, en règles pures (G-3, 29/11) : une lecture refusée
//! n'établit jamais une liste vide, elle se relance d'elle-même ; une page inconnue d'une liste qui
//! n'est pas fraîche se RELIT avant d'être dite introuvable. Sans moteur ni fenêtre : l'horloge est
//! passée en argument, les essais rejouent la course (`registry_state_tests.rs`).
use std::time::{Duration, Instant};

/// Une liste plus jeune que cela n'est pas redemandée par un simple survol.
pub(crate) const FRESH: Duration = Duration::from_secs(30);
/// Une page inconnue d'une liste plus vieille que cela : on relit avant de dire qu'elle n'existe pas.
pub(crate) const SURE: Duration = Duration::from_secs(2);
/// Les relances d'une lecture refusée (puis toutes les 30 s, tant que la session dure).
pub(crate) const RETRIES: [Duration; 3] = [Duration::from_secs(2), Duration::from_secs(5), Duration::from_secs(15)];

/// Ce que la prise fait d'un `nav`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mount {
    /// L'hôte de la page (connue, ou registre pas encore établi, ou lecture en vol : il attend).
    Host,
    /// Relire d'abord, puis l'hôte, qui attend la réponse.
    RefreshThenHost,
    /// Rien : la liste fait foi et ne connaît pas cette page.
    Nothing,
}

#[derive(Default)]
pub(crate) struct ListState {
    /// Le moteur a répondu pour CETTE session (la liste, même vide, fait foi).
    pub settled: bool,
    pub asked_at: Option<Instant>,
    pub serial: u64,
    /// Une lecture est en vol : une page inconnue attend sa réponse avant d'être dite introuvable.
    pub pending: bool,
    /// La dernière lecture a répondu (refusée : la liste gardée est « à relire »).
    pub confirmed: bool,
    /// Les lectures refusées de suite (le pas de la relance).
    pub failures: usize,
}

impl ListState {
    /// Une nouvelle session (ou aucune : `signed_in` faux, la liste vide fait foi).
    pub fn reset(&mut self, signed_in: bool) {
        *self = Self {
            settled: !signed_in,
            serial: self.serial + 1,
            ..Self::default()
        };
    }

    /// Une lecture part : son numéro (seule la dernière compte).
    pub fn ask(&mut self, now: Instant) -> u64 {
        self.serial += 1;
        self.asked_at = Some(now);
        self.pending = true;
        self.serial
    }

    /// La réponse de la lecture `serial` : faux si une demande plus récente l'a dépassée.
    pub fn accept(&mut self, serial: u64) -> bool {
        if serial != self.serial {
            return false;
        }
        self.settled = true;
        self.pending = false;
        self.confirmed = true;
        self.failures = 0;
        true
    }

    /// La lecture `serial` est refusée : la liste d'avant reste (jamais une liste vide qui ferait
    /// foi), elle est à relire ; rend le délai de la relance (aucune si une demande plus récente
    /// l'a dépassée).
    pub fn refuse(&mut self, serial: u64) -> Option<Duration> {
        if serial != self.serial {
            return None;
        }
        self.pending = false;
        self.confirmed = false;
        let delay = RETRIES.get(self.failures).copied().unwrap_or(FRESH);
        self.failures += 1;
        Some(delay)
    }

    /// À redemander par un survol ou l'ouverture d'une page : vieillie, ou refusée.
    pub fn stale(&self, now: Instant) -> bool {
        !self.pending && (!self.confirmed || self.asked_at.is_none_or(|asked| now.duration_since(asked) > FRESH))
    }

    /// La liste fait-elle foi pour dire qu'une page n'existe pas (lue sans refus il y a peu) ?
    pub fn sure(&self, now: Instant) -> bool {
        self.confirmed && self.asked_at.is_some_and(|asked| now.duration_since(asked) < SURE)
    }

    /// Ce que la prise fait d'un `nav` que la liste connaît (`known`) ou non ; `signed_in` faux :
    /// aucune session, la liste vide fait foi.
    pub fn mount(&self, known: bool, signed_in: bool, now: Instant) -> Mount {
        if known || !self.settled || self.pending {
            Mount::Host
        } else if !signed_in || self.sure(now) {
            Mount::Nothing
        } else {
            Mount::RefreshThenHost
        }
    }

    /// L'hôte d'une page inconnue peut-il dire « introuvable » (aucune lecture en vol) ?
    pub fn may_say_missing(&self) -> bool {
        self.settled && !self.pending
    }
}

#[cfg(test)]
#[path = "registry_state_tests.rs"]
mod tests;
