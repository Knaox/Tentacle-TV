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
use crate::offline::state::OfflineState;
use crate::session::SessionMode;

const ABILITIES: &str = "account.abilities";
const ABILITIES_PATH: &str = "/api/account/abilities";
/// Un refus se redemande : vite d'abord (un serveur essoufflé), puis à ce rythme.
const REFUSED_SOON_MS: [u64; 2] = [5_000, 30_000];
const REFUSED_EVERY_MS: u64 = 300_000;
/// Au-delà de la mémoire du serveur (`POLICY_TTL_MS`, trente secondes).
const CONFIRM_MS: u64 = 35_000;
/// Au retour devant, les droits relus depuis moins que cela valent encore.
const FRONT_INTERVAL_MS: i64 = 60_000;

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
    /// Le compte n'a pas répondu depuis trente jours : hors ligne, il ne se tient plus pour valide.
    pub expired: bool,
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
        expired: false,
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
        expired: super::expiry::is_over(context),
        ready,
        active,
    }
}

/// Relit au serveur ce que ce compte peut garder, et le retient. Une panne laisse le dernier mot en vigueur ; un refus
/// se redemande : il peut n'être qu'un doute, ou ne plus valoir sans que personne l'annonce.
pub async fn learn(context: &CoreContext) {
    if read_right(context).await == Some(false) {
        ask_again(context);
    }
}

/// Un droit vient de changer. Le serveur garde trente secondes ce que Jellyfin lui a dit : prévenue aussitôt, l'app
/// peut lire la réponse d'avant. Une seconde question, passé ce délai, a le dernier mot.
pub async fn learn_a_change(context: &CoreContext) {
    learn(context).await;
    if context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.local.confirming_right, true)) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(CONFIRM_MS).await;
        task.with_state(|state: &mut OfflineState| state.local.confirming_right = false);
        learn(&task).await;
    });
}

/// L'app revient devant : elle a pu manquer l'annonce d'un droit changé. Au plus une fois par minute.
pub async fn learn_in_front(context: &CoreContext) {
    let now_ms = context.now_ms();
    let fresh = context.read_state(|state: &OfflineState| {
        (state.local.learned_ms).is_some_and(|at| now_ms.saturating_sub(at) < FRONT_INTERVAL_MS)
    });
    if !fresh {
        learn(context).await;
    }
}

/// Ce que le serveur vient de dire du droit de garder ; `None` : rien (hors ligne, panne, serveur d'avant, direct).
async fn read_right(context: &CoreContext) -> Option<bool> {
    let user_id = own_session(context).filter(|_| !offline_now(context))?;
    let before = view(context).await;
    let now_ms = context.now_ms();
    context.with_state(|state: &mut OfflineState| state.local.learned_ms = Some(now_ms));
    let _ = keep_capabilities(context, true).await;
    let mut right = None;
    if context.capabilities.server_has(ABILITIES)
        && let Ok(server) = context.tentacle()
        && let Ok(said) = server.get::<Value>(ABILITIES_PATH).await
        // La session a pu changer pendant la question : un profil ne parle jamais au nom du compte.
        && own_session(context).as_deref() == Some(user_id.as_str())
    {
        // Une réponse qui n'en parle pas n'est pas un refus.
        right = said.get("keepOffline").and_then(Value::as_bool);
    }
    if let Some(right) = right
        && let Some(next) = remember_keep_right(remembered(context).await.as_deref(), &user_id, right)
    {
        let _ = context.services.store.set(OFFLINE_KEEP_RIGHT_KEY, &next).await;
    }
    if view(context).await != before {
        announce_changed(context);
    }
    right
}

/// Le dernier mot retenu pour le compte de la session est-il un refus ?
async fn refused(context: &CoreContext) -> bool {
    let Some(user_id) = own_session(context) else {
        return false;
    };
    last_keep_right(remembered(context).await.as_deref(), Some(&user_id)) == Some(false)
}

/// Refusé : le serveur dit « non » aussi quand Jellyfin tarde à lui répondre, et un droit rendu dans le tableau de bord
/// de Jellyfin ne s'annonce pas. La question revient vite, puis toutes les cinq minutes, app devant, tant qu'il refuse.
fn ask_again(context: &CoreContext) {
    if context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.local.asking_right, true)) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        let mut soon = REFUSED_SOON_MS.into_iter();
        while refused(&task).await {
            task.timers.wait(soon.next().unwrap_or(REFUSED_EVERY_MS)).await;
            if !super::device::behind(&task) && refused(&task).await {
                let _ = read_right(&task).await;
            }
        }
        task.with_state(|state: &mut OfflineState| state.local.asking_right = false);
    });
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
