//! La PORTÉE de la musique gardée, rassemblée par le cœur — ce que
//! `useMusicOfflineSurface` lisait de cinq sources (coquille, capacité, profil
//! ouvert, droit `keepOffline` du compte, droits de l'extension) : l'écran ne
//! donne que « la coquille garde-t-elle la musique », le reste est lu ici.
//!
//! Le droit du compte suit `useAccountKeepRight` : le mot du serveur à la
//! session DU COMPTE (jamais un profil), retenu sur l'appareil
//! (`tentacle_offline_keep_right`) pour le jour sans réseau.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::extension::music_extension;
use crate::octave::features::FEATURES;
use crate::octave::offline::kept::{KeptMusicCollection, KeptMusicTrack};
use crate::octave::offline::rules::{MusicOfflineInputs, MusicOfflineSurface, music_offline_surface};
use crate::octave::rights::read_music_rights;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;
use crate::offline::rights::{
    OFFLINE_ACCOUNT_SESSION_KEY, OFFLINE_KEEP_RIGHT_KEY, OFFLINE_PROFILE_SESSION_KEY, OFFLINE_TOKEN_KEY,
    OFFLINE_USER_KEY, OfflineKeepAbilities, OfflineKeepAbilitiesState, OfflineSessionStorage, is_profile_session_in,
    keep_right_of, last_keep_right, remember_keep_right,
};
use crate::session::SessionMode;

const ACCOUNT_ABILITIES_PATH: &str = "/api/account/abilities";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineLiveAsk {
    /// La coquille garde la musique (le bureau ; jamais un navigateur).
    pub native: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineLiveTold {
    /// Ce qui a été lu : à redonner à `offlineSurface` quand seul `hasContent` change.
    pub inputs: MusicOfflineInputs,
    pub surface: MusicOfflineSurface,
    /// La musique gardée du compte de l'appareil.
    pub tracks: Vec<KeptMusicTrack>,
    pub collections: Vec<KeptMusicCollection>,
}

/// Une session de profil est ouverte (la marque de `tentacle_profile_session`, relue comme le moteur).
async fn profile_session(context: &CoreContext) -> bool {
    let store = &context.services.store;
    let profile_session = store.get(OFFLINE_PROFILE_SESSION_KEY).await.ok().flatten();
    if profile_session.is_none() {
        return false;
    }
    let storage = OfflineSessionStorage {
        token: store.get(OFFLINE_TOKEN_KEY).await.ok().flatten(),
        user: store.get(OFFLINE_USER_KEY).await.ok().flatten(),
        profile_session,
        account_session: store.get(OFFLINE_ACCOUNT_SESSION_KEY).await.ok().flatten(),
    };
    is_profile_session_in(&storage)
}

/// Le mot du serveur sur `keepOffline` ; `None` : pas su (pas de réponse).
async fn told_keep_offline(context: &CoreContext) -> Option<bool> {
    let server = context.tentacle().ok()?;
    let request = server.request(HttpMethod::Get, ACCOUNT_ABILITIES_PATH, &[]);
    let response = context.host.http.send(request).await.ok()?;
    if !response.is_success() {
        return None;
    }
    let answer: Value = serde_json::from_slice(&response.body).ok()?;
    answer.get("keepOffline").and_then(Value::as_bool)
}

/// `useAccountKeepRight` : « granted », « refused », « legacy » ou « unknown ».
async fn keep_right(context: &CoreContext, profile: bool, ask: bool) -> String {
    let session = context.session.current();
    let Some(session) = session.filter(|session| session.mode == SessionMode::Server) else {
        // En direct, Jellyfin tient le droit (`EnableContentDownloading`, relu par le plan) : le comportement d'avant.
        return "legacy".to_owned();
    };
    let store = &context.services.store;
    let account_id = session.user.id.clone();
    let remembered = store.get(OFFLINE_KEEP_RIGHT_KEY).await.ok().flatten();
    let state = if !context.capabilities.server_has("account.abilities") {
        OfflineKeepAbilitiesState::Legacy
    } else if profile || !ask {
        OfflineKeepAbilitiesState::Pending
    } else {
        match told_keep_offline(context).await {
            Some(keep_offline) => {
                if let Some(next) = remember_keep_right(remembered.as_deref(), &account_id, keep_offline) {
                    let _ = store.set(OFFLINE_KEEP_RIGHT_KEY, &next).await;
                }
                OfflineKeepAbilitiesState::Known {
                    abilities: OfflineKeepAbilities { keep_offline },
                }
            }
            None => OfflineKeepAbilitiesState::Pending,
        }
    };
    let last = last_keep_right(remembered.as_deref(), Some(&account_id));
    serde_json::to_value(keep_right_of(&state, last))
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Ce que l'extension dit de ses droits (`rights`), si elle sait fournir un titre à garder.
async fn provider_keep(context: &CoreContext, readable: bool) -> (Option<String>, Option<bool>) {
    let Some(provider) = music_extension(context).await else {
        return (None, None);
    };
    let (Some(_), Some(rights)) = (provider.route("offline"), provider.route("rights")) else {
        return (None, None);
    };
    if !readable {
        return (Some(provider.plugin_id), None);
    }
    let Ok(server) = context.tentacle() else {
        return (Some(provider.plugin_id), None);
    };
    let request = server.request(HttpMethod::Get, &rights, &[]);
    let told = match context.host.http.send(request).await {
        Ok(response) if response.is_success() => serde_json::from_slice::<Value>(&response.body)
            .ok()
            .and_then(|raw| read_music_rights(&raw))
            .map(|rights| rights.keep_offline),
        _ => None,
    };
    (Some(provider.plugin_id), told)
}

/// La portée seule, pour un téléphone : rien ne traverse que ce qui se propose. `ask_server` faux, ou sans réseau : ce que
/// l'appareil sait déjà.
pub(super) async fn surface(context: &CoreContext, ask_server: bool) -> MusicOfflineSurface {
    let online = ask_server && !crate::connectivity::offline_now(context);
    gather(context, true, online).await.surface
}

pub async fn live(context: &CoreContext, ask: OfflineLiveAsk) -> OfflineLiveTold {
    gather(context, ask.native, true).await
}

/// `rights` : le serveur et l'extension disent leurs droits maintenant ; sinon, ceux qu'on se rappelle.
async fn gather(context: &CoreContext, native: bool, rights: bool) -> OfflineLiveTold {
    // Ce que le serveur sait faire D'ABORD, comme tout appel de musique (`capabilities_ready`) : le bureau lit la
    // portée dès que la séance est posée, avant que la configuration ait répondu — elle disait alors « rien à
    // garder » (`library: false`) et la tenue à jour du lancement ne partait jamais (vague 4L, L-10). Hors ligne,
    // rien à attendre.
    if rights && !crate::connectivity::offline_now(context) {
        crate::octave::net::capabilities_ready(context).await;
    }
    let capability = FEATURES
        .iter()
        .find(|feature| feature.key == "octave.offline")
        .is_some_and(|feature| context.capabilities.provider_of(feature, context).is_some());
    let profile = profile_session(context).await;
    let (tracks, collections) = match music_handle::handle(context, OfflineMusicIntent::MusicList).await {
        Ok(OfflineMusicAnswer::MusicList(kept)) => (
            kept.tracks.into_iter().map(|track| track.track).collect(),
            kept.collections,
        ),
        _ => (Vec::new(), Vec::new()),
    };
    let keep_right = keep_right(context, profile, rights).await;
    let (provider_id, provider_keep) = if native && capability && rights {
        provider_keep(context, !profile).await
    } else {
        (None, None)
    };
    let inputs = MusicOfflineInputs {
        native,
        capability,
        profile_session: profile,
        keep_right,
        has_content: !tracks.is_empty(),
        provider_id,
        provider_keep,
    };
    OfflineLiveTold {
        surface: music_offline_surface(&inputs),
        inputs,
        tracks,
        collections,
    }
}
