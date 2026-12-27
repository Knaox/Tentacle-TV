//! Ce que le LECTEUR signale au moteur de synchronisation : « je charge », « prêt », « je recharge »,
//! lecture ↔ pause — la règle du transport du bureau de référence (`useDesktopTransport.ts`),
//! PURE (l'heure est donnée, en millisecondes). Elle vivait dans le bureau GPUI (`wt_port/signals.rs`) ;
//! au moteur, le web, le mobile et la TV la partageront (audit H-10 de la vague 4H).
//!
//! Le moteur déclare « je charge » en ouvrant un titre et attend le « prêt » du lecteur : sans lui,
//! la salle attend pour toujours. Ici :
//!  - le média chargé, stable depuis `WT_READY_STABLE_MS` → « prêt » (un flux transcodé démarre
//!    souvent par 200 à 500 ms de lecture puis un cache vide : lâcher la salle à la première image
//!    la ferait repartir pour la regeler aussitôt) ;
//!  - cache vide → « je charge », tout de suite ;
//!  - un saut encore en vol après `WT_SEEK_STALL_MS` (saut lointain d'un flux HLS) → « je charge » ;
//!  - un RECHARGEMENT (qualité, piste : le flux se rouvre) → « je recharge », la salle se gèle sur
//!    la position qu'il vise ;
//!  - lecture ↔ pause : seulement une fois le média chargé (les bascules du chargement ne sont pas
//!    des gestes), et à l'instant où il l'est — la salle qui l'attend le tient alors en pause.
//!
//! Aucune parité TypeScript : la règle d'origine est un crochet React (minuteries, `useRef`), pas
//! une fonction ; ses délais sont ceux de `useDesktopTransport.ts` (`READY_STABLE_MS`, `SEEK_STALL_MS`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// `READY_STABLE_MS` : le média chargé et stable depuis autant → « prêt ».
pub const WT_READY_STABLE_MS: f64 = 400.0;
/// `SEEK_STALL_MS` : un saut encore en vol après autant → « je charge ».
pub const WT_SEEK_STALL_MS: f64 = 1_200.0;

/// Ce que le lecteur dit de lui à un instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtPlayerFacts {
    /// Le flux est ouvert et une première image a été montrée.
    pub media_ready: bool,
    /// En attente de données (cache vide).
    pub buffering: bool,
    pub seeking: bool,
    pub paused: bool,
}

/// Ce qu'il y a à dire au moteur de synchronisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "signal", rename_all = "camelCase")]
#[ts(export)]
pub enum WtTransportSignal {
    /// « Je charge » (vrai) ou « prêt » (faux).
    Buffering {
        buffering: bool,
    },
    /// Le flux se rouvre : la salle se gèle où il va reprendre.
    Reloading,
    PlayState {
        paused: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Loading,
    Stalled,
    /// Téléphone : un saut en vol attend ses données. Presque toujours un instant, et la salle sait déjà le saut.
    Refilling,
    Seeking,
    Steady,
}

/// L'état de la règle, d'un fait du lecteur au suivant (un par lecteur monté).
#[derive(Clone, Debug, Default)]
pub struct WtTransport {
    /// Où en est le lecteur, depuis quand (ms), et si ce qu'il y avait à en dire est dit.
    phase: Option<(Phase, f64, bool)>,
    /// Le lecteur a déjà été prêt pour ce titre : un chargement de plus est un RECHARGEMENT.
    was_ready: bool,
    paused: Option<bool>,
    /// Un saut qui traîne ne se dit que s'il attend ses données (téléphone).
    quiet_seeks: bool,
}

impl WtTransport {
    /// La règle d'un téléphone : un saut en vol n'y vaut pas « je charge ». Seule l'attente de données le dit, et celle d'un
    /// saut seulement si elle dure : dite aussitôt, elle gelait la salle à chaque saut, pour quelques centièmes de seconde.
    pub fn with_quiet_seeks() -> Self {
        Self {
            quiet_seeks: true,
            ..Self::default()
        }
    }

    /// Ce qui vient d'être dit n'est pas parti : à redire tant que c'est vrai.
    pub fn unsay(&mut self) {
        if let Some((.., said)) = self.phase.as_mut() {
            *said = false;
        }
    }

    /// Dans combien de millisecondes un délai échoit sans nouveau fait ; `None` : rien n'est en attente.
    pub fn next_due(&self, now: f64) -> Option<f64> {
        let (phase, since, _) = self.phase.filter(|(.., said)| !said)?;
        let wait = match phase {
            Phase::Steady => WT_READY_STABLE_MS,
            Phase::Refilling => WT_SEEK_STALL_MS,
            Phase::Seeking if !self.quiet_seeks => WT_SEEK_STALL_MS,
            Phase::Stalled => 0.0,
            Phase::Seeking | Phase::Loading => return None,
        };
        Some((since + wait - now).max(0.0))
    }

    /// Ce qu'il y a à dire au moteur, maintenant (`now` en millisecondes, horloge monotone). À
    /// rappeler à chaque fait du lecteur ET de loin en loin : les délais « stable » et « saut qui
    /// traîne » échoient sans nouveau fait.
    pub fn step(&mut self, facts: WtPlayerFacts, now: f64) -> Vec<WtTransportSignal> {
        let phase = match facts {
            WtPlayerFacts { media_ready: false, .. } => Phase::Loading,
            WtPlayerFacts {
                buffering: true,
                seeking: true,
                ..
            } if self.quiet_seeks => Phase::Refilling,
            WtPlayerFacts { buffering: true, .. } => Phase::Stalled,
            WtPlayerFacts { seeking: true, .. } => Phase::Seeking,
            _ => Phase::Steady,
        };
        if self.phase.is_none_or(|(current, ..)| current != phase) {
            self.phase = Some((phase, now, false));
        }
        let mut out = Vec::new();
        if let Some((_, since, said)) = self.phase.as_mut().filter(|(.., said)| !*said) {
            let waited = (now - *since).max(0.0);
            let due = match phase {
                Phase::Loading => self.was_ready.then_some(WtTransportSignal::Reloading),
                Phase::Stalled => Some(WtTransportSignal::Buffering { buffering: true }),
                Phase::Refilling => {
                    (waited >= WT_SEEK_STALL_MS).then_some(WtTransportSignal::Buffering { buffering: true })
                }
                Phase::Seeking => (!self.quiet_seeks && waited >= WT_SEEK_STALL_MS)
                    .then_some(WtTransportSignal::Buffering { buffering: true }),
                Phase::Steady => {
                    (waited >= WT_READY_STABLE_MS).then_some(WtTransportSignal::Buffering { buffering: false })
                }
            };
            // Un premier chargement n'a rien à dire (le moteur l'a déclaré) : c'est « dit ».
            *said = due.is_some() || phase == Phase::Loading;
            out.extend(due);
        }
        if phase == Phase::Loading {
            // Les bascules de pause d'un chargement ne sont pas des gestes ; à son terme, l'état se redit.
            self.paused = None;
        } else {
            self.was_ready = true;
            if self.paused != Some(facts.paused) {
                self.paused = Some(facts.paused);
                // La pause se dit AVANT le « prêt » : la salle qui attend tient le lecteur en pause.
                out.insert(0, WtTransportSignal::PlayState { paused: facts.paused });
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "transport_tests.rs"]
mod tests;
