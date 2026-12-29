//! QUAND dire « Prêt à regarder hors ligne », et de quels titres. PUR.
//!
//! Dès que plus rien ne TOURNE ni n'attend une place, les titres arrivés depuis la dernière annonce se disent, en une
//! fois. Un titre en pause — ou qui attend le Wi-Fi — n'en retient aucun : il se dira à son tour (recette Android du
//! 21/10, D4 : trois titres finis, aucune annonce, pendant qu'un quatrième restait « En attente »).

use std::collections::HashMap;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::rows::OfflineStatus;

const DISK_FULL: &str = "disk-full";

#[derive(Clone, Debug, Default)]
pub struct ReadyBatch {
    /// La dernière photo de la file ; `None` : aucune, il n'y a rien à comparer.
    before: Option<HashMap<i64, OfflineStatus>>,
    /// Arrivés depuis la dernière annonce.
    arrived: Vec<i64>,
}

/// Ce qui se dit MAINTENANT, par fichier.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadyStep {
    pub ready: Vec<i64>,
    /// Arrêtés à l'instant faute de place.
    pub disk_full: Vec<i64>,
    /// Un transfert part après un moment sans rien.
    pub started: bool,
}

fn runs(status: OfflineStatus) -> bool {
    matches!(status, OfflineStatus::Queued | OfflineStatus::Downloading)
}

impl ReadyBatch {
    pub fn step(&mut self, entries: &[OfflineListEntry]) -> ReadyStep {
        let now: HashMap<i64, OfflineStatus> = (entries.iter())
            .map(|entry| (entry.file.id, entry.file.status))
            .collect();
        // La première photo ne dit rien : un titre déjà prêt au lancement ne s'annonce pas.
        let Some(before) = self.before.replace(now) else {
            return ReadyStep::default();
        };
        let mut step = ReadyStep::default();
        for entry in entries {
            let (id, status) = (entry.file.id, entry.file.status);
            if before.get(&id).is_none_or(|before| *before == status) {
                continue;
            }
            if status == OfflineStatus::Complete {
                self.arrived.push(id);
            }
            if status == OfflineStatus::Error && entry.file.error_code.as_deref() == Some(DISK_FULL) {
                step.disk_full.push(id);
            }
        }
        // Prêt puis retiré avant la fin du lot : il ne se dit pas.
        let whole = |id: &i64| {
            (entries.iter()).any(|entry| entry.file.id == *id && entry.file.status == OfflineStatus::Complete)
        };
        self.arrived.retain(whole);
        let running = entries.iter().any(|entry| runs(entry.file.status));
        step.started = running && !before.values().any(|status| runs(*status));
        if !running {
            step.ready = std::mem::take(&mut self.arrived);
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::entry;
    use super::*;
    use OfflineStatus::{Complete, Downloading, Error, Paused, Queued};

    fn list(of: &[(i64, OfflineStatus)]) -> Vec<OfflineListEntry> {
        of.iter()
            .map(|(id, status)| entry(*id, *status, (0, None), None))
            .collect()
    }

    fn said(steps: &[&[(i64, OfflineStatus)]]) -> Vec<Vec<i64>> {
        let mut batch = ReadyBatch::default();
        let said = steps.iter().map(|entries| batch.step(&list(entries)).ready);
        said.filter(|ready| !ready.is_empty()).collect()
    }

    #[test]
    fn a_lot_is_said_once_when_its_last_transfer_ends() {
        assert_eq!(
            said(&[
                &[(1, Downloading), (2, Queued)],
                &[(1, Complete), (2, Downloading)],
                &[(1, Complete), (2, Complete)]
            ]),
            [[1, 2]]
        );
    }

    #[test]
    fn a_paused_title_holds_nobody_back_and_is_said_in_its_turn() {
        assert_eq!(
            said(&[
                &[(1, Downloading), (2, Paused)],
                &[(1, Complete), (2, Paused)],
                &[(1, Complete), (2, Downloading)],
                &[(1, Complete), (2, Complete)]
            ]),
            [[1], [2]]
        );
    }

    #[test]
    fn what_was_there_at_launch_or_has_gone_is_not_said() {
        assert!(said(&[&[(1, Complete)], &[(1, Complete)]]).is_empty());
        assert_eq!(
            said(&[
                &[(1, Downloading), (2, Downloading)],
                &[(1, Complete), (2, Downloading)],
                &[(2, Complete)]
            ]),
            [[2]]
        );
    }

    #[test]
    fn a_full_disk_and_a_first_start_are_said_at_once() {
        let mut batch = ReadyBatch::default();
        batch.step(&list(&[(1, Paused)]));
        assert!(batch.step(&list(&[(1, Downloading)])).started);
        let mut full = list(&[(1, Error)]);
        full[0].file.error_code = Some(DISK_FULL.into());
        assert_eq!(batch.step(&full).disk_full, [1]);
        assert_eq!(batch.step(&full), ReadyStep::default());
    }
}
