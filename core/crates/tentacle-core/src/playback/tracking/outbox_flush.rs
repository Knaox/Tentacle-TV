//! Le VIDAGE de la file des rapports : au démarrage, au retour au premier
//! plan, au retour du réseau.
//!
//! Portage à l'identique de `flushPlaybackOutbox` (`hooks/playbackOutbox.ts`,
//! api-client). Jamais de rapport périmé : une entrée ne part pas si Jellyfin
//! a vu une lecture du titre DEPUIS, ni pour le titre en cours de lecture, ni
//! pour un autre compte ou un autre appareil que ceux qui l'ont écrite (un
//! rejumelage ne vide jamais les rapports du compte précédent avec le jeton
//! du suivant).
//!
//! Le TypeScript attendait le réseau au milieu de sa boucle (`await`). Ici, le
//! vidage est un automate que l'hôte fait avancer : il rend la QUESTION
//! suivante (`OutboxFlushStep`), l'hôte y répond (`last_played`,
//! `stop_sent`), jusqu'à `Done`. Entre deux questions la file peut changer —
//! une lecture du titre a pu commencer — : elle est relue juste avant l'envoi.
//! Un seul vidage à la fois : l'hôte n'en tient qu'un, un appel pendant un
//! vidage le rejoint.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::outbox::{OUTBOX_MAX_AGE_MS, OUTBOX_MAX_ATTEMPTS, OutboxEntry, OutboxOwner, PlaybackOutbox, same_owner};
use super::reports::TrackingPlaybackState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OutboxFlushResult {
    pub sent: f64,
    pub dropped: f64,
    pub kept: f64,
}

/// Ce que le vidage attend de l'hôte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OutboxFlushStep {
    /// La dernière lecture du titre connue de Jellyfin ? (`last_played`)
    #[serde(rename = "lastPlayedAt", rename_all = "camelCase")]
    LastPlayedAt { item_id: String },
    /// Poster cet arrêt ; l'a-t-il pris ? (`stop_sent`)
    #[serde(rename = "sendStop", rename_all = "camelCase")]
    SendStop {
        item_id: String,
        state: TrackingPlaybackState,
    },
    /// Le vidage est fini.
    #[serde(rename = "done")]
    Done { result: OutboxFlushResult },
}

/// Ce que Jellyfin sait de la dernière lecture d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export)]
pub enum OutboxLastPlayed {
    /// Lu pour la dernière fois à cet instant (ms).
    At { at: f64 },
    /// Jamais lu.
    Never,
    /// Le titre n'existe plus.
    Gone,
    /// Le serveur ne répond pas.
    Unreachable,
}

/// Un vidage en cours : ce qui attendait à son départ, et où il en est.
#[derive(Clone, Debug, PartialEq)]
pub struct OutboxFlush {
    /// La session du départ ; `None` : rien ne part ni ne se jette.
    owner: Option<OutboxOwner>,
    pending: Vec<(String, OutboxEntry)>,
    index: usize,
    result: OutboxFlushResult,
}

impl OutboxFlush {
    /// Ouvre un vidage : ce qui attend, hors le titre en cours de lecture.
    /// Sans session, rien ne part ni ne se jette : la session revenue videra.
    pub fn start(outbox: &PlaybackOutbox, owner: Option<&OutboxOwner>) -> Self {
        let pending = match owner {
            None => Vec::new(),
            Some(_) => outbox
                .entries()
                .entries()
                .into_iter()
                .filter(|(item_id, _)| Some(*item_id) != outbox.live_item_id())
                .map(|(item_id, entry)| (item_id.to_owned(), entry.clone()))
                .collect(),
        };
        Self {
            owner: owner.cloned(),
            pending,
            index: 0,
            result: OutboxFlushResult::default(),
        }
    }

    /// Avance jusqu'à la prochaine question : les entrées trop vieilles, trop
    /// tentées ou d'un autre propriétaire sont jetées en chemin.
    pub fn advance(&mut self, outbox: &mut PlaybackOutbox, now_ms: f64) -> OutboxFlushStep {
        while let (Some((item_id, entry)), Some(owner)) = (self.pending.get(self.index), self.owner.as_ref()) {
            let stale = now_ms - entry.recorded_at > OUTBOX_MAX_AGE_MS || entry.attempts >= OUTBOX_MAX_ATTEMPTS;
            if stale || !same_owner(&entry.owner, owner) {
                outbox.settle(item_id, entry.recorded_at);
                self.result.dropped += 1.0;
                self.index += 1;
                continue;
            }
            return OutboxFlushStep::LastPlayedAt {
                item_id: item_id.clone(),
            };
        }
        OutboxFlushStep::Done { result: self.result }
    }

    /// La réponse à `LastPlayedAt`.
    pub fn last_played(
        &mut self,
        outbox: &mut PlaybackOutbox,
        answer: OutboxLastPlayed,
        now_ms: f64,
    ) -> OutboxFlushStep {
        let Some((item_id, entry)) = self.pending.get(self.index) else {
            return OutboxFlushStep::Done { result: self.result };
        };
        let played_since = match answer {
            OutboxLastPlayed::Unreachable => {
                // Serveur muet : tout reste pour le prochain vidage.
                self.result.kept += (self.pending.len() - self.index) as f64;
                self.index = self.pending.len();
                return OutboxFlushStep::Done { result: self.result };
            }
            OutboxLastPlayed::Gone => true,
            OutboxLastPlayed::At { at } => at > entry.recorded_at,
            OutboxLastPlayed::Never => false,
        };
        if played_since {
            outbox.settle(item_id, entry.recorded_at);
            self.result.dropped += 1.0;
            self.index += 1;
            return self.advance(outbox, now_ms);
        }
        // Relu juste avant l'envoi : une lecture du titre a pu commencer entre-temps.
        let current = outbox.entries().get(item_id);
        let unchanged = current.is_some_and(|current| current.recorded_at == entry.recorded_at);
        if !unchanged || outbox.live_item_id() == Some(item_id.as_str()) {
            self.index += 1;
            return self.advance(outbox, now_ms);
        }
        OutboxFlushStep::SendStop {
            item_id: item_id.clone(),
            state: entry.state.clone(),
        }
    }

    /// La réponse à `SendStop` : pris, l'entrée sort ; refusé, une tentative de plus.
    pub fn stop_sent(&mut self, outbox: &mut PlaybackOutbox, taken: bool, now_ms: f64) -> OutboxFlushStep {
        if let Some((item_id, entry)) = self.pending.get(self.index) {
            if taken {
                outbox.settle(item_id, entry.recorded_at);
                self.result.sent += 1.0;
            } else {
                outbox.count_attempt(item_id, entry.recorded_at);
                self.result.kept += 1.0;
            }
            self.index += 1;
        }
        self.advance(outbox, now_ms)
    }
}
