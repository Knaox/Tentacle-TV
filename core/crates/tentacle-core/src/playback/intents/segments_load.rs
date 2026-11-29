//! Sur la porte : le CHARGEMENT des passages d'un titre (intro, résumé,
//! générique), réseau compris — dans les deux modes.
//!
//! Avec un serveur Tentacle, c'est SON résolveur qui répond ; en direct, le
//! cœur interroge Jellyfin et résout lui-même (`segments::load`). Le client ne
//! choisit pas : il demande les passages d'un titre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::segments::{PlaybackSegmentsResponse, load_playback_segments};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackSegmentsLoadIntent {
    /// Les passages d'un titre — le contrat que lisent les lecteurs. Refus :
    /// `invalid_item_id`, `no_session`. Une source muette n'est pas un refus.
    #[serde(rename = "loadSegments", rename_all = "camelCase")]
    LoadSegments { item_id: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackSegmentsLoadAnswer {
    /// `null` : le serveur Tentacle n'a pas rendu le contrat (serveur d'avant,
    /// réseau, réponse étrangère) — le lecteur lit sans passages. En direct,
    /// le contrat est toujours rendu, vide si Jellyfin ne dit rien.
    #[serde(rename = "loadSegments")]
    LoadSegments(Option<PlaybackSegmentsResponse>),
}

pub async fn handle(
    context: &CoreContext,
    intent: PlaybackSegmentsLoadIntent,
) -> Result<PlaybackSegmentsLoadAnswer, Refusal> {
    Ok(match intent {
        PlaybackSegmentsLoadIntent::LoadSegments { item_id } => {
            PlaybackSegmentsLoadAnswer::LoadSegments(load_playback_segments(context, &item_id).await?)
        }
    })
}
