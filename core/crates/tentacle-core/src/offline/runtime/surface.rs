//! CE QUI SE MONTRE du hors ligne à cette session : rien pendant un profil, rien pour un compte à qui le serveur le
//! refuse ; sinon garder, si cette connexion et ce compte le peuvent, et ce que l'appareil a déjà.
//!
//! Le droit se lit au serveur (`/api/account/abilities`, capacité `account.abilities`) et se RETIENT par compte, sous
//! la clé des appareils d'aujourd'hui (`tentacle_offline_keep_right`) : hors ligne, le dernier mot fait foi. En
//! direct, Jellyfin seul décide (sa politique, `keep_capabilities`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::local::{viewer, with_base};
use super::step::announce_changed;
use crate::connectivity::offline_now;
use crate::context::CoreContext;
use crate::offline::engine::listing::list_for_user;
use crate::offline::engine::rows::OfflineStatus;
use crate::offline::intents::keep::keep_capabilities;
use crate::offline::rights::{
    OFFLINE_KEEP_RIGHT_KEY, OfflineKeepAbilities, OfflineKeepAbilitiesState, OfflineKeepRight, OfflineSurfaceInput,
    keep_right_of, last_keep_right, offline_surface_of, remember_keep_right,
};
use crate::offline::rules::catalog::{DeviceIndex, DeviceItemState};
use crate::session::SessionMode;

const ABILITIES: &str = "account.abilities";
const ABILITIES_PATH: &str = "/api/account/abilities";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSurfaceView {
    /// Montrer QUOI QUE CE SOIT du hors ligne : l'entrée de la barre, la page, les réglages, le suivi.
    pub visible: bool,
    /// Proposer « Garder hors ligne ».
    pub can_keep: bool,
    /// Proposer une version allégée.
    pub can_light: bool,
    /// Le droit du compte de l'appareil, même pendant un profil : la musique d'Octave et « Qui regarde ? » en dépendent.
    pub keep_right: OfflineKeepRight,
    /// Les titres entiers sur l'appareil, et ceux qui arrivent.
    pub ready: i64,
    pub active: i64,
}

/// Un film ou un épisode sur l'appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineDeviceItem {
    pub item_id: String,
    pub state: DeviceItemState,
}

/// Ce que l'appareil garde d'une série ou d'une saison.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineDeviceGroup {
    pub id: String,
    pub kept: i64,
    pub active: i64,
}

/// Tout ce que les cartes et les fiches demandent : « ce titre est-il déjà ici ? »
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineOnDevice {
    pub items: Vec<OfflineDeviceItem>,
    pub groups: Vec<OfflineDeviceGroup>,
}

async fn remembered(context: &CoreContext) -> Option<String> {
    context.services.store.get(OFFLINE_KEEP_RIGHT_KEY).await.ok().flatten()
}

/// La session du compte de l'appareil, seule à voir le hors ligne.
fn own_session(context: &CoreContext) -> Option<String> {
    viewer(context).ok().flatten()
}

/// Un profil est ouvert, ou personne : rien ne se montre. Reste le dernier mot dit au compte de l'appareil.
fn hidden(context: &CoreContext, raw: Option<&str>) -> OfflineSurfaceView {
    let account = with_base(context, |opened| Ok(opened.account().map(str::to_owned)));
    let last = last_keep_right(raw, account.ok().flatten().as_deref());
    OfflineSurfaceView {
        visible: false,
        can_keep: false,
        can_light: false,
        keep_right: keep_right_of(&OfflineKeepAbilitiesState::Pending, last),
        ready: 0,
        active: 0,
    }
}

pub async fn view(context: &CoreContext) -> OfflineSurfaceView {
    let raw = remembered(context).await;
    let Some(user_id) = own_session(context) else {
        return hidden(context, raw.as_deref());
    };
    let count = |wanted: fn(OfflineStatus) -> bool| {
        with_base(context, |opened| {
            super::local::stored(list_for_user(opened.engine.db(), &user_id))
        })
        .map(|entries| entries.iter().filter(|entry| wanted(entry.file.status)).count())
        .ok()
        .and_then(|count| i64::try_from(count).ok())
        .unwrap_or(0)
    };
    let ready = count(|status| status == OfflineStatus::Complete);
    let active = count(|status| matches!(status, OfflineStatus::Queued | OfflineStatus::Downloading));
    let last = last_keep_right(raw.as_deref(), Some(&user_id));
    // Un serveur d'avant, ou aucun : seules les capacités du transfert décident. Hors ligne, on ne sait pas lequel :
    // un refus retenu vaut toujours.
    let legacy = context.session.mode() == Some(SessionMode::Direct)
        || (!offline_now(context) && !context.capabilities.server_has(ABILITIES));
    let state = match last {
        _ if legacy => OfflineKeepAbilitiesState::Legacy,
        Some(keep_offline) => OfflineKeepAbilitiesState::Known {
            abilities: OfflineKeepAbilities { keep_offline },
        },
        None => OfflineKeepAbilitiesState::Pending,
    };
    let rights = keep_capabilities(context, false)
        .await
        .map(|read| read.capabilities)
        .ok();
    let keep_right = keep_right_of(&state, last);
    let surface = offline_surface_of(&OfflineSurfaceInput {
        profile_session: false,
        keep_right,
        engine_can_keep: rights.as_ref().is_some_and(|rights| rights.downloads),
        has_content: ready > 0,
    });
    OfflineSurfaceView {
        visible: surface.visible,
        can_keep: surface.can_keep,
        can_light: surface.can_keep && rights.is_some_and(|rights| rights.light_downloads),
        keep_right,
        ready,
        active,
    }
}

/// Relit au serveur ce que ce compte peut garder, et le retient. Une panne laisse le dernier mot en vigueur.
pub async fn learn(context: &CoreContext) {
    let Some(user_id) = own_session(context).filter(|_| !offline_now(context)) else {
        return;
    };
    let before = view(context).await;
    let _ = keep_capabilities(context, true).await;
    if context.capabilities.server_has(ABILITIES)
        && let Ok(server) = context.tentacle()
        && let Ok(said) = server.get::<Value>(ABILITIES_PATH).await
        // La session a pu changer pendant la question : un profil ne parle jamais au nom du compte.
        && own_session(context).as_deref() == Some(user_id.as_str())
    {
        let right = said.get("keepOffline").and_then(Value::as_bool) == Some(true);
        if let Some(next) = remember_keep_right(remembered(context).await.as_deref(), &user_id, right) {
            let _ = context.services.store.set(OFFLINE_KEEP_RIGHT_KEY, &next).await;
        }
    }
    if view(context).await != before {
        announce_changed(context);
    }
}

pub fn on_device(context: &CoreContext) -> OfflineOnDevice {
    let Some(user_id) = own_session(context) else {
        return OfflineOnDevice::default();
    };
    let entries = with_base(context, |opened| {
        super::local::stored(list_for_user(opened.engine.db(), &user_id))
    });
    let Ok(entries) = entries else {
        return OfflineOnDevice::default();
    };
    let index = DeviceIndex::of(&entries);
    let count = |number: usize| i64::try_from(number).unwrap_or(i64::MAX);
    let mut found = OfflineOnDevice::default();
    for entry in &entries {
        let id = &entry.file.item_id;
        if let Some(state) = index
            .item_state(id)
            .filter(|_| found.items.iter().all(|item| item.item_id != *id))
        {
            found.items.push(OfflineDeviceItem {
                item_id: id.clone(),
                state,
            });
        }
        for group in [&entry.series_id, &entry.season_id].into_iter().flatten() {
            if found.groups.iter().all(|known| known.id != *group) {
                found.groups.push(OfflineDeviceGroup {
                    id: group.clone(),
                    kept: count(index.kept_in(group)),
                    active: count(index.active_in(group)),
                });
            }
        }
    }
    found
}
