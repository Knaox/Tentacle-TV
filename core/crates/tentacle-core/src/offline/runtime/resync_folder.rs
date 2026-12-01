//! Le DRAIN d'un rapport au nom d'un DOSSIER — « Saison vue », « vu » d'une série, posés hors ligne
//! (J-5). Le geste d'en ligne visait tout le dossier chez le serveur : il est rejoué tel quel,
//! sauf pour les épisodes que le serveur a vus APRÈS le geste (dernier écrivain gagne, épisode par
//! épisode, à la date de leur `LastPlayedDate`). Personne ne les a touchés : UNE requête, comme en
//! ligne. Sinon : épisode par épisode, ceux du serveur plus récents laissés tels quels.

use super::resync_net::{fetch_children, push};
use crate::jellyfin::JellyfinClient;
use crate::offline::engine::reconcile::OfflineServerUserData;
use crate::offline::rules::sync::{OfflineDrainOutcome, OfflineReportFacts, OfflineServerLastPlayed, server_is_newer};

/// Ce que le rejeu a fait.
pub(super) struct FolderReplay {
    pub outcome: OfflineDrainOutcome,
    /// Les épisodes dont le serveur a pris l'état du geste : sa lecture d'AVANT l'envoi est périmée.
    pub pushed: Vec<String>,
    /// Les épisodes que le serveur a vus après le geste : leur état serveur s'applique à l'appareil.
    pub newer: Vec<OfflineServerUserData>,
}

impl FolderReplay {
    fn stop(pushed: Vec<String>, newer: Vec<OfflineServerUserData>) -> Self {
        Self {
            outcome: OfflineDrainOutcome::Stop,
            pushed,
            newer,
        }
    }
}

pub(super) async fn replay(jellyfin: &JellyfinClient, user_id: &str, facts: &OfflineReportFacts) -> FolderReplay {
    let Some(children) = fetch_children(jellyfin, user_id, &facts.item_id).await else {
        // Le serveur ne répond pas : le rapport attend le prochain tour.
        return FolderReplay::stop(Vec::new(), Vec::new());
    };
    let (newer, rest): (Vec<_>, Vec<_>) = children
        .into_iter()
        .partition(|child| server_is_newer(facts, Some(&OfflineServerLastPlayed::from(child))));
    if newer.is_empty() {
        let outcome = push(jellyfin, user_id, facts).await;
        let pushed = match outcome {
            OfflineDrainOutcome::Synced => rest.into_iter().map(|child| child.item_id).collect(),
            _ => Vec::new(),
        };
        return FolderReplay { outcome, pushed, newer };
    }
    let mut pushed = Vec::new();
    for child in rest {
        let one = OfflineReportFacts {
            item_id: child.item_id.clone(),
            ..facts.clone()
        };
        match push(jellyfin, user_id, &one).await {
            OfflineDrainOutcome::Stop => return FolderReplay::stop(pushed, newer),
            OfflineDrainOutcome::Synced => pushed.push(child.item_id),
            OfflineDrainOutcome::Skipped => {}
        }
    }
    FolderReplay {
        outcome: OfflineDrainOutcome::Synced,
        pushed,
        newer,
    }
}
