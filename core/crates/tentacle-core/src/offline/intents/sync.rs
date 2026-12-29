//! Sur la porte : la RESYNCHRONISATION de l'état de visionnage — ce qui a été
//! regardé hors ligne repart vers le serveur, et ce que le serveur a vu
//! ailleurs revient sur l'appareil. Le cœur fait le réseau lui-même, par la
//! session (`runtime/resync.rs`) : jamais une requête rendue au client.
//!
//! Pour le compte de l'APPAREIL ; pendant un profil, rien ne se lit et rien
//! ne part. Avant `engineOpen` : `offline_closed`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::account_photo;
use crate::offline::engine::local_playback::{OfflinePendingReport, pending_reports};
use crate::offline::engine::reconcile::complete_item_ids;
use crate::offline::runtime;
use crate::offline::runtime::local::{stored, viewer, with_base};
use crate::offline::runtime::resync::{self, OfflineSyncResult, OfflineSyncScope};
use crate::offline::runtime::returns;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineSyncIntent {
    /// Les rapports qui attendent de repartir vers le serveur : un par titre,
    /// le plus récent.
    #[serde(rename = "pendingReports")]
    PendingReports,
    /// Un tour de resynchronisation, dans les deux sens : la file est élaguée,
    /// l'état serveur des titres concernés est lu, chaque rapport en attente
    /// est poussé (un à la fois ; le serveur plus récent l'emporte ; une panne
    /// arrête le tour et le reste attend), puis l'état serveur plus récent
    /// que le local est appliqué. `scope` : les titres des rapports en attente
    /// (`pending`, à l'arrêt d'une lecture) ou tous ceux de l'appareil (`all`,
    /// au retour en ligne et au premier plan — au plus une fois par minute,
    /// sauf `force`). Un seul tour à la fois : le demander pendant qu'il vole
    /// rend ce qu'il aura fait. Rien ici ne doit tourner pendant une lecture
    /// locale : c'est à l'appelant de s'en garder.
    #[serde(rename = "syncPlaybackState")]
    SyncPlaybackState {
        scope: OfflineSyncScope,
        #[serde(default)]
        #[ts(optional = nullable)]
        force: Option<bool>,
    },
    /// Les titres COMPLETS gardés par le compte de l'appareil (ce dont on
    /// demande au serveur s'ils lui sont toujours visibles).
    #[serde(rename = "completeItemIds")]
    CompleteItemIds,
    /// PRÉPARER le hors ligne, EN LIGNE (vague 4I) : l'instantané de « Reprendre » tel que Tentacle le
    /// montre (I-12), puis, en tâche de fond, la photo des titres gardés avant la photo du moteur (v7)
    /// — une fois, un titre à la fois. Après chaque tour complet (`syncPlaybackState { all }`). Hors
    /// ligne, pendant un profil, moteur fermé : rien.
    #[serde(rename = "prepareOffline")]
    PrepareOffline,
    /// Le compte vient de changer de photo : la copie de l'appareil suit. `gone` : il quitte l'appareil, elle aussi.
    #[serde(rename = "accountPhoto")]
    AccountPhoto { gone: bool },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineSyncAnswer {
    #[serde(rename = "pendingReports")]
    PendingReports(Vec<OfflinePendingReport>),
    #[serde(rename = "syncPlaybackState")]
    SyncPlaybackState(OfflineSyncResult),
    #[serde(rename = "completeItemIds")]
    CompleteItemIds(Vec<String>),
    #[serde(rename = "prepareOffline")]
    PrepareOffline(()),
    #[serde(rename = "accountPhoto")]
    AccountPhoto(()),
}

pub async fn handle(context: &CoreContext, intent: OfflineSyncIntent) -> Result<OfflineSyncAnswer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    Ok(match intent {
        OfflineSyncIntent::PendingReports => OfflineSyncAnswer::PendingReports(match viewer(context)? {
            Some(user_id) => with_base(context, |opened| stored(pending_reports(opened.engine.db(), &user_id)))?,
            None => Vec::new(),
        }),
        OfflineSyncIntent::SyncPlaybackState { scope, force } => {
            OfflineSyncAnswer::SyncPlaybackState(resync::sync(context, scope, force.unwrap_or(false)).await?)
        }
        OfflineSyncIntent::CompleteItemIds => OfflineSyncAnswer::CompleteItemIds(match viewer(context)? {
            Some(user_id) => with_base(context, |opened| {
                stored(complete_item_ids(opened.engine.db(), &user_id))
            })?,
            None => Vec::new(),
        }),
        OfflineSyncIntent::PrepareOffline => {
            returns::prepare(context).await;
            OfflineSyncAnswer::PrepareOffline(())
        }
        OfflineSyncIntent::AccountPhoto { gone } => {
            if gone {
                account_photo::forget(context);
            } else {
                account_photo::follow(context).await;
            }
            OfflineSyncAnswer::AccountPhoto(())
        }
    })
}
