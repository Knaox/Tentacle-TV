//! MÉNAGER YouTube depuis un appareil — le modèle du serveur
//! (`apps/backend/src/services/trailers/youtubeGuard.ts`, `sourceGuard.ts`),
//! à l'échelle d'UN appareil : en connexion directe chaque appareil extrait
//! pour lui-même, mais tous ceux d'un foyer sortent par la MÊME adresse, que
//! YouTube place sous vérification après ~150 extractions (relevé du
//! 2026-10-14). D'où des budgets bien plus bas que ceux du serveur :
//! - le DISJONCTEUR : YouTube demande une vérification ou dit sa limite → plus
//!   aucune extraction pendant 30 min, doublées à chaque rechute jusqu'à 4 h,
//!   remises à zéro par la première réussie ; ouvert, une LECTURE-sonde (un
//!   geste de l'utilisateur) passe toutes les 5 minutes ;
//! - le budget des APERÇUS : 20 extractions par heure glissante ;
//! - le budget des LECTURES : 30 par heure.
//!
//! Le temps est passé en argument (ms) : pur, essayé à l'horloge factice.

use std::collections::VecDeque;

pub const PREVIEW_EXTRACTIONS_PER_HOUR: usize = 20;
pub const PLAYBACK_EXTRACTIONS_PER_HOUR: usize = 30;
const HOUR_MS: i64 = 3_600_000;
const BREAKER_BASE_MS: i64 = 30 * 60_000;
const BREAKER_MAX_MS: i64 = 4 * 60 * 60_000;
const PROBE_EVERY_MS: i64 = 5 * 60_000;

/// Pour quoi on extrait : un aperçu (personne n'a rien demandé) ou une lecture (un geste).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Preview,
    Playback,
}

/// Pourquoi YouTube bride l'adresse : la vérification anti-robot, ou sa limite de débit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Bot,
    Limit,
}

/// Pourquoi une extraction ne part pas maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardRefusal {
    /// Le disjoncteur est ouvert encore `remaining_ms`.
    Blocked { remaining_ms: i64 },
    /// Le budget de l'heure est épuisé ; une place dans `retry_after_ms`.
    Budget { retry_after_ms: i64 },
}

/// N départs par fenêtre glissante (`SlidingBudget`).
#[derive(Debug, Default)]
struct SlidingBudget {
    starts: VecDeque<i64>,
}

impl SlidingBudget {
    fn refusal(&mut self, limit: usize, now: i64) -> Option<i64> {
        while self.starts.front().is_some_and(|start| *start <= now - HOUR_MS) {
            self.starts.pop_front();
        }
        (self.starts.len() >= limit).then(|| self.starts.front().map_or(0, |start| start + HOUR_MS - now))
    }

    fn count(&mut self, now: i64) {
        self.starts.push_back(now);
    }
}

/// Le garde-fou de cet appareil (en mémoire : il repart plein à chaque lancement).
#[derive(Debug)]
pub struct YoutubeGuard {
    open_until: i64,
    next_open_ms: i64,
    last_probe_at: Option<i64>,
    previews: SlidingBudget,
    playbacks: SlidingBudget,
}

impl Default for YoutubeGuard {
    fn default() -> Self {
        Self {
            open_until: 0,
            next_open_ms: BREAKER_BASE_MS,
            last_probe_at: None,
            previews: SlidingBudget::default(),
            playbacks: SlidingBudget::default(),
        }
    }
}

impl YoutubeGuard {
    /// Ce qu'il reste de la pause en cours (0 : aucune).
    pub fn remaining_ms(&self, now: i64) -> i64 {
        (self.open_until - now).max(0)
    }

    /// Une extraction peut-elle partir maintenant ? `Ok` : oui, et elle est COMPTÉE.
    pub fn take(&mut self, purpose: Purpose, now: i64) -> Result<(), GuardRefusal> {
        let remaining_ms = self.remaining_ms(now);
        if remaining_ms > 0 {
            // Une seule lecture-sonde toutes les cinq minutes : c'est elle qui refermera le disjoncteur.
            let probe_due = self.last_probe_at.is_none_or(|at| now - at >= PROBE_EVERY_MS);
            if purpose == Purpose::Preview || !probe_due {
                return Err(GuardRefusal::Blocked { remaining_ms });
            }
            self.last_probe_at = Some(now);
            self.playbacks.count(now);
            return Ok(());
        }
        let (budget, limit) = match purpose {
            Purpose::Preview => (&mut self.previews, PREVIEW_EXTRACTIONS_PER_HOUR),
            Purpose::Playback => (&mut self.playbacks, PLAYBACK_EXTRACTIONS_PER_HOUR),
        };
        if let Some(retry_after_ms) = budget.refusal(limit, now) {
            return Err(GuardRefusal::Budget { retry_after_ms });
        }
        budget.count(now);
        Ok(())
    }

    /// YouTube bride l'adresse : plus rien pendant la durée en cours, la suivante doublée.
    /// Sans effet tant que le disjoncteur est déjà ouvert (des échecs simultanés ne le prolongent pas).
    pub fn trip(&mut self, now: i64) {
        if self.remaining_ms(now) > 0 {
            return;
        }
        self.open_until = now + self.next_open_ms;
        self.next_open_ms = (self.next_open_ms * 2).min(BREAKER_MAX_MS);
    }

    /// Une extraction a réussi : YouTube répond de nouveau, le disjoncteur se referme.
    pub fn success(&mut self) {
        self.open_until = 0;
        self.next_open_ms = BREAKER_BASE_MS;
        self.last_probe_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: i64 = 60_000;

    #[test]
    fn previews_stop_at_their_hourly_budget_and_playback_keeps_its_own() {
        let mut guard = YoutubeGuard::default();
        for index in 0..PREVIEW_EXTRACTIONS_PER_HOUR as i64 {
            assert_eq!(guard.take(Purpose::Preview, index * MINUTE), Ok(()));
        }
        let now = 25 * MINUTE;
        // La première place se libère une heure après le premier départ.
        assert_eq!(
            guard.take(Purpose::Preview, now),
            Err(GuardRefusal::Budget {
                retry_after_ms: 35 * MINUTE
            })
        );
        assert_eq!(guard.take(Purpose::Playback, now), Ok(()));
        assert_eq!(guard.take(Purpose::Preview, 60 * MINUTE + 1), Ok(()));
    }

    #[test]
    fn a_block_pauses_everything_then_doubles_and_a_success_resets() {
        let mut guard = YoutubeGuard::default();
        guard.trip(0);
        assert_eq!(
            guard.take(Purpose::Preview, MINUTE),
            Err(GuardRefusal::Blocked {
                remaining_ms: 29 * MINUTE
            })
        );
        // Des échecs simultanés ne prolongent pas la pause.
        guard.trip(MINUTE);
        assert_eq!(guard.remaining_ms(MINUTE), 29 * MINUTE);
        // Rechute après la pause : une heure cette fois, puis deux, jusqu'à quatre.
        guard.trip(31 * MINUTE);
        assert_eq!(guard.remaining_ms(31 * MINUTE), 60 * MINUTE);
        for _ in 0..5 {
            let after = guard.open_until + 1;
            guard.trip(after);
        }
        assert_eq!(guard.next_open_ms, BREAKER_MAX_MS);
        guard.success();
        assert_eq!(guard.take(Purpose::Preview, guard.open_until + 1), Ok(()));
        guard.trip(0);
        assert_eq!(guard.remaining_ms(0), 30 * MINUTE);
    }

    #[test]
    fn while_blocked_one_playback_probes_every_five_minutes() {
        let mut guard = YoutubeGuard::default();
        guard.trip(0);
        assert_eq!(guard.take(Purpose::Playback, MINUTE), Ok(()));
        assert!(matches!(
            guard.take(Purpose::Playback, 2 * MINUTE),
            Err(GuardRefusal::Blocked { .. })
        ));
        assert_eq!(guard.take(Purpose::Playback, 6 * MINUTE), Ok(()));
        assert!(matches!(
            guard.take(Purpose::Preview, 7 * MINUTE),
            Err(GuardRefusal::Blocked { .. })
        ));
    }
}
