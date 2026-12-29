//! L'AVIS qu'un téléphone montre sur le film : UN seul à la fois, celui qui explique les autres, et son geste. L'app en écrit
//! les mots et tient son compte à rebours ; il se chasse (`adviceSeen`) ou se prend (`adviceTaken`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::report::PlayerPhase;
use super::seat::Seat;
use super::state::Session;
use super::wait::PlayerWaiting;
use crate::playback::problems::ProblemActionKey;
use crate::playback::quality::QualityDropNoticeView;
use crate::playback::recovery::JellyfinOutageCopy;

/// Le temps de lire « Masqué », et de l'annuler (millisecondes).
const UNDO_MS: f64 = 6_000.0;

/// L'avis à montrer : un seul, celui qui explique les autres. `key` : le même avis ne se rejoue pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerAdvice {
    /// Jellyfin ne répond pas ; `long` : son geste est « Réessayer ».
    Outage {
        key: String,
        copy: JellyfinOutageCopy,
        long: bool,
        duration_ms: f64,
    },
    /// L'image n'arrive plus : le serveur ne suit pas (`converted`), ou le réseau. Son geste : une qualité plus légère.
    Stall {
        key: String,
        converted: bool,
        can_lower: bool,
    },
    /// « Qualité réduite » ; `forgettable` : son geste est « Ne plus afficher ».
    Quality {
        key: String,
        notice: QualityDropNoticeView,
        forgettable: bool,
    },
    /// « Ne plus afficher » vient d'être choisi : son geste l'annule.
    QualityHidden { key: String, duration_ms: f64 },
}

impl Session {
    /// Jellyfin en panne d'abord, puis l'image qui n'arrive plus, puis la qualité qui baisse.
    pub(super) fn advice(&self) -> Option<PlayerAdvice> {
        if self.facts.phase == PlayerPhase::Ended {
            return None;
        }
        if let Some(outage) = &self.outage.notice {
            return Some(PlayerAdvice::Outage {
                key: format!("outage:{}", outage.occasion),
                copy: outage.copy,
                long: outage.long,
                duration_ms: outage.duration_ms,
            });
        }
        if let Some(PlayerWaiting::Stall { converted }) = self.waiting()
            && self.screen.closed_stall != Some(self.loads)
        {
            return Some(PlayerAdvice::Stall {
                key: format!("stall:{}", self.loads),
                converted,
                can_lower: self.lighter().is_some(),
            });
        }
        if self.screen.hidden {
            return Some(PlayerAdvice::QualityHidden {
                key: "hidden".to_owned(),
                duration_ms: UNDO_MS,
            });
        }
        let (notice, forgettable) = self.screen.quality.clone().filter(|_| self.screen.seen)?;
        Some(PlayerAdvice::Quality {
            key: notice.key.clone(),
            notice,
            forgettable,
        })
    }
}

/// Un geste sur l'avis montré.
enum AdviceStep {
    Outage,
    Nothing,
    Lower,
    Forget(bool),
}

impl Seat {
    /// Le bouton de saut, la question ont changé : la page d'un téléphone en dépend.
    pub(super) fn tell_the_phone(&self) {
        if self.with(|session| session.on_a_phone()) == Some(true) {
            self.tell();
        }
    }

    /// L'avis a fini son temps, ou on l'a chassé.
    pub(super) fn advice_seen(&self) {
        let outage = self.with(|session| {
            match session.advice()? {
                PlayerAdvice::Outage { .. } => return Some(true),
                PlayerAdvice::Stall { .. } => session.screen.closed_stall = Some(session.loads),
                PlayerAdvice::QualityHidden { .. } => session.screen.hidden = false,
                PlayerAdvice::Quality { .. } => session.screen.quality = None,
            }
            Some(false)
        });
        match outage.flatten() {
            Some(true) => self.outage_seen(None),
            Some(false) => self.tell(),
            None => {}
        }
    }

    /// Le geste que l'avis propose.
    pub(super) fn advice_taken(&self) {
        let step = self.with(|session| {
            Some(match session.advice()? {
                PlayerAdvice::Outage { .. } => AdviceStep::Outage,
                PlayerAdvice::Stall { can_lower, .. } => {
                    session.screen.closed_stall = Some(session.loads);
                    if can_lower {
                        AdviceStep::Lower
                    } else {
                        AdviceStep::Nothing
                    }
                }
                PlayerAdvice::Quality { forgettable, .. } => {
                    session.screen.quality = None;
                    session.screen.hidden = forgettable;
                    if forgettable {
                        AdviceStep::Forget(true)
                    } else {
                        AdviceStep::Nothing
                    }
                }
                PlayerAdvice::QualityHidden { .. } => {
                    session.screen.hidden = false;
                    AdviceStep::Forget(false)
                }
            })
        });
        match step.flatten() {
            Some(AdviceStep::Outage) => return self.retry_from_notice(),
            Some(AdviceStep::Lower) => self.act_on_problem(ProblemActionKey::LowerQuality),
            Some(AdviceStep::Forget(forever)) => self.quality_notice_seen(forever),
            Some(AdviceStep::Nothing) | None => {}
        }
        self.tell();
    }
}
