//! Sur la porte : les À-CÔTÉS d'un fichier gardé que le cœur va chercher
//! lui-même, par le réseau de la session — aujourd'hui les side-cars de
//! sous-titres (`runtime/subtitles.rs`).
//!
//! Pour le compte de l'APPAREIL (pendant un profil : `offline_profile_session`).
//! Avant `engineOpen` : `offline_closed`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::runtime;
use crate::offline::runtime::subtitles::{self, OfflineSubtitlesReport};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineSidecarIntent {
    /// Fait venir les sous-titres texte prévus pour ce fichier et qui manquent
    /// encore sur le disque (ceux déjà là comptent, sans rien redemander) —
    /// dès que le média est remis au pilote, et de nouveau pour réparer. Un
    /// sous-titre qui n'arrive pas ne bloque jamais le média.
    #[serde(rename = "fetchSubtitles", rename_all = "camelCase")]
    FetchSubtitles { file_id: i64 },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineSidecarAnswer {
    #[serde(rename = "fetchSubtitles")]
    FetchSubtitles(OfflineSubtitlesReport),
}

pub async fn handle(context: &CoreContext, intent: OfflineSidecarIntent) -> Result<OfflineSidecarAnswer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    Ok(match intent {
        OfflineSidecarIntent::FetchSubtitles { file_id } => {
            OfflineSidecarAnswer::FetchSubtitles(subtitles::fetch(context, file_id).await?)
        }
    })
}
