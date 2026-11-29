//! Sur la porte : la MESURE DU DÉBIT de la connexion, faite et tenue par le
//! cœur, et rattachée au titre qui la lit — l'épisode suivant refait la mesure.
//!
//! Dans les deux modes : le témoin (`GET /Playback/BitrateTest?size=N`) part
//! par le client de la session — Jellyfin lui-même en direct, le proxy du
//! serveur Tentacle sinon. Une mesure prise sur une voie ne vaut pas pour une
//! autre. Rien n'est jamais un refus : sans mesure, `bitrate` est `null`, et
//! l'appelant n'applique AUCUN plafond.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::plan::{self, PlaybackItemBitrate};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackBitrateIntent {
    /// Lance la mesure en tâche de fond si le cache est froid (au montage de
    /// l'accueil, du lecteur). Répond tout de suite.
    #[serde(rename = "primeBitrate")]
    PrimeBitrate,
    /// Mesure le débit et attend le résultat ; une mesure fraîche (moins de
    /// dix minutes, même voie) est rendue telle quelle.
    #[serde(rename = "measureBitrate")]
    MeasureBitrate,
    /// La dernière mesure, si elle est fraîche et prise sur la voie de la session.
    #[serde(rename = "cachedBitrate")]
    CachedBitrate,
    /// Le débit qui vaut pour ce titre : celui du cache s'il possède la mesure
    /// (ou s'il est le premier lu), sinon une NOUVELLE mesure, attendue au
    /// plus `maxWaitMs` (2,5 s) — l'ancienne servant de repli.
    #[serde(rename = "itemBitrate", rename_all = "camelCase")]
    ItemBitrate {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        max_wait_ms: Option<f64>,
    },
    /// Le titre doit-il attendre une nouvelle mesure avant de choisir son flux ?
    #[serde(rename = "itemBitratePending", rename_all = "camelCase")]
    ItemBitratePending { item_id: String },
    /// Oublie le titre qui possède la mesure (changement de serveur).
    #[serde(rename = "resetItemBitrate")]
    ResetItemBitrate,
}

/// Une mesure du débit, en bits/s ; `null` : aucune — aucun plafond.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlaybackBitrateMeasure {
    pub bitrate: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackBitrateAnswer {
    #[serde(rename = "primeBitrate")]
    PrimeBitrate(()),
    #[serde(rename = "measureBitrate")]
    MeasureBitrate(PlaybackBitrateMeasure),
    #[serde(rename = "cachedBitrate")]
    CachedBitrate(PlaybackBitrateMeasure),
    #[serde(rename = "itemBitrate")]
    ItemBitrate(PlaybackItemBitrate),
    #[serde(rename = "itemBitratePending")]
    ItemBitratePending(bool),
    #[serde(rename = "resetItemBitrate")]
    ResetItemBitrate(()),
}

pub async fn handle(context: &CoreContext, intent: PlaybackBitrateIntent) -> Result<PlaybackBitrateAnswer, Refusal> {
    use PlaybackBitrateAnswer as A;
    use PlaybackBitrateIntent as I;
    Ok(match intent {
        I::PrimeBitrate => {
            plan::prime_bitrate(context);
            A::PrimeBitrate(())
        }
        I::MeasureBitrate => A::MeasureBitrate(PlaybackBitrateMeasure {
            bitrate: plan::measure_bitrate(context).await,
        }),
        I::CachedBitrate => A::CachedBitrate(PlaybackBitrateMeasure {
            bitrate: plan::cached_bitrate_now(context),
        }),
        I::ItemBitrate { item_id, max_wait_ms } => {
            A::ItemBitrate(plan::bitrate_for_item(context, &item_id, max_wait_ms).await)
        }
        I::ItemBitratePending { item_id } => A::ItemBitratePending(plan::item_bitrate_pending(context, &item_id)),
        I::ResetItemBitrate => {
            plan::reset_item_bitrate(context);
            A::ResetItemBitrate(())
        }
    })
}
