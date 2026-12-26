//! « Qui regarde ? » quand le serveur ne répond pas : on n'y reste jamais bloqué. « Continuer hors
//! ligne » s'offre si le COMPTE DE L'APPAREIL garde ici un titre complet et qu'aucun serveur ne lui a
//! refusé d'en garder (`offline::rights`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::profile_session::{
    ACCOUNT_SESSION_KEY, PROFILE_SESSION_KEY, SessionKeys, USER_KEY, account_user_id_in,
};
use crate::context::CoreContext;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::rights::{
    OFFLINE_KEEP_RIGHT_KEY, OfflineKeepAbilitiesState, OfflinePickerUnreachableInput, keep_right_of, last_keep_right,
    picker_unreachable_exits,
};
use crate::offline::{OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent};

/// Les sorties offertes ; réessayer et se déconnecter le sont toujours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoExits {
    pub go_offline: bool,
}

/// Un titre complet gardé ici ; `None` : le moteur ne tient pas les titres gardés de cet appareil.
async fn keeps_something(context: &CoreContext) -> Option<bool> {
    let intent = OfflineIntent::Engine(Box::new(OfflineEngineIntent::List));
    match crate::offline::handle(context, intent).await {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => {
                Some(entries.iter().any(|entry| entry.file.status == OfflineStatus::Complete))
            }
            _ => None,
        },
        _ => None,
    }
}

/// `has_content` : ce que la plateforme en sait, tant qu'elle tient elle-même ses titres gardés.
pub async fn exits(context: &CoreContext, has_content: Option<bool>) -> WhoExits {
    let store = &context.services.store;
    let read = |key: &'static str| async move { store.get(key).await.ok().flatten() };
    let keys = SessionKeys {
        user: read(USER_KEY).await,
        account_session: read(ACCOUNT_SESSION_KEY).await,
        profile_session: read(PROFILE_SESSION_KEY).await,
        ..SessionKeys::default()
    };
    let said = last_keep_right(
        read(OFFLINE_KEEP_RIGHT_KEY).await.as_deref(),
        account_user_id_in(&keys).as_deref(),
    );
    let has_content = match has_content {
        Some(known) => Some(known),
        None => keeps_something(context).await,
    };
    WhoExits {
        go_offline: picker_unreachable_exits(&OfflinePickerUnreachableInput {
            offline_supported: true,
            keep_right: keep_right_of(&OfflineKeepAbilitiesState::Pending, said),
            has_content,
        })
        .go_offline,
    }
}
