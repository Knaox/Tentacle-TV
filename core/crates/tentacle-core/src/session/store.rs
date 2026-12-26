//! Où la session DORT entre deux lancements : le stockage de l'app, sous les
//! clés d'aujourd'hui — mêmes noms, mêmes formats. Une app mise à jour
//! retrouve sa session ; une app d'avant relit ce que celle-ci écrit.
//!
//! | Clé | Valeur |
//! |---|---|
//! | `tentacle_token` | le jeton, brut (Jellyfin, appareil ou profil) — au coffre là où l'app l'y range |
//! | `tentacle_user` | le compte, en JSON (`{"Id","Name",…}`) : sa présence EST la session |
//! | `tentacle_server_url` | l'adresse du serveur Tentacle, sans `/api` (bureau, mobile, TV) |
//! | `tentacle_device_id` | la graine de l'appareil (UUID), tirée une fois |
//! | `tentacle_device_id_jf` | l'identité d'appareil ADOPTÉE du serveur |
//! | `tentacle_credentials` | mobile : `{"username","password"}`, pour la ré-authentification |
//! | `tentacle_direct_session` | NOUVELLE — `{"baseUrl","serverId","deviceId"}` : la session est en direct |
//! | `tentacle_last_session_mode` | NOUVELLE — `server` ou `direct` : la DERNIÈRE session ouverte (H-13) ; elle survit à la déconnexion |

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::state::{Session, SessionMode, SessionUser};
use super::tentacle::TentacleAccess;
use crate::context::CoreContext;
use crate::host::{HostError, Platform};
use crate::jellyfin::{JellyfinAccess, JellyfinIdentity, JellyfinRoute};
use crate::net::normalize_base_url;

pub const KEY_TOKEN: &str = "tentacle_token";
pub const KEY_USER: &str = "tentacle_user";
pub const KEY_SERVER_URL: &str = "tentacle_server_url";
pub const KEY_DEVICE_ID: &str = "tentacle_device_id";
pub const KEY_DEVICE_ID_JF: &str = "tentacle_device_id_jf";
pub const KEY_DIRECT: &str = "tentacle_direct_session";
/// La dernière session ouverte (`server` / `direct`) : la déconnexion ramène à SA connexion (H-13).
pub const KEY_LAST_MODE: &str = "tentacle_last_session_mode";
/// Mobile : `{"username","password"}`, pour se ré-authentifier (au coffre).
pub const KEY_CREDENTIALS: &str = "tentacle_credentials";
/// Héritées : plus jamais écrites, seulement effacées au changement de serveur.
const LEGACY_KEYS: [&str; 2] = ["tentacle_jellyfin_token", "tentacle_jellyfin_url"];
/// Ce qui dit qu'une session est en DIRECT, et sur quel Jellyfin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectRecord {
    pub base_url: String,
    pub server_id: Option<String>,
    /// L'identité présentée à Jellyfin par CETTE session (le jeton y est lié).
    pub device_id: String,
    /// L'empreinte du jeton de cette session : une app d'AVANT la connexion directe (retour de
    /// TestFlight à l'App Store) écrit un autre jeton sans connaître cette marque, qui ne vaut alors
    /// plus rien — sans elle, le jeton d'un serveur Tentacle partirait chez ce Jellyfin. Absente
    /// d'une marque plus ancienne : on la croit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_mark: Option<String>,
}

/// L'empreinte d'un jeton (SHA-256, seize signes) : elle le reconnaît sans rien en dire.
pub fn token_mark(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().take(8).map(|byte| format!("{byte:02x}")).collect()
}

/// La graine de l'appareil : relue, ou tirée et gardée à la première demande
/// (`getOrCreateDeviceId`). Elle ne change jamais et ne quitte pas l'appareil.
pub async fn device_seed(context: &CoreContext) -> Result<String, HostError> {
    let store = &context.services.store;
    if let Some(seed) = store.get(KEY_DEVICE_ID).await?.filter(|seed| !seed.is_empty()) {
        return Ok(seed);
    }
    let seed = context.random.uuid_v4();
    store.set(KEY_DEVICE_ID, &seed).await?;
    Ok(seed)
}

/// L'adresse du proxy Jellyfin d'un serveur Tentacle.
pub fn proxy_url(server_url: &str) -> String {
    format!("{}/api/jellyfin", normalize_base_url(server_url))
}

/// Les accès d'une session en mode SERVEUR.
pub async fn server_access(
    context: &CoreContext,
    server_url: &str,
    token: Option<String>,
) -> Result<(JellyfinAccess, TentacleAccess), HostError> {
    let device = context.services.device().await?;
    // Le client web est le seul dont la session vit (aussi) dans un cookie.
    let with_credentials = device.platform == Platform::Web;
    // L'identité adoptée du serveur d'abord, la graine sinon (`getDeviceId`).
    let adopted = context.services.store.get(KEY_DEVICE_ID_JF).await?;
    let device_id = match adopted.filter(|id| !id.is_empty()) {
        Some(id) => id,
        None => device_seed(context).await?,
    };
    let server_url = normalize_base_url(server_url).to_owned();
    Ok((
        JellyfinAccess {
            base_url: proxy_url(&server_url),
            route: JellyfinRoute::TentacleProxy,
            identity: JellyfinIdentity::new(&device, device_id),
            token: token.clone(),
            with_credentials,
        },
        TentacleAccess {
            server_url,
            token,
            with_credentials,
        },
    ))
}

/// Relit la session laissée par un lancement précédent ; `None` s'il n'y en a
/// pas. Ne touche PAS au réseau : comme aujourd'hui, la session est crue sur
/// parole au démarrage, et vérifiée ensuite (`validate`).
pub async fn load(context: &CoreContext) -> Result<Option<Session>, HostError> {
    let store = &context.services.store;
    let Some(user) = store
        .get_json::<Value>(KEY_USER)
        .await?
        .and_then(SessionUser::from_json)
    else {
        return Ok(None);
    };
    let token = store.get(KEY_TOKEN).await?.filter(|token| !token.is_empty());

    let direct =
        store
            .get_json::<DirectRecord>(KEY_DIRECT)
            .await?
            .filter(|record| match (&record.token_mark, &token) {
                (Some(mark), Some(token)) => *mark == token_mark(token),
                _ => true,
            });
    if let Some(direct) = direct {
        // En direct, pas de session sans jeton : rien d'autre ne l'atteste.
        let Some(token) = token else {
            return Ok(None);
        };
        let device = context.services.device().await?;
        return Ok(Some(Session {
            mode: SessionMode::Direct,
            user,
            jellyfin: JellyfinAccess {
                base_url: direct.base_url,
                route: JellyfinRoute::Direct,
                identity: JellyfinIdentity::new(&device, direct.device_id),
                token: Some(token),
                with_credentials: false,
            },
            server: None,
            server_id: direct.server_id,
        }));
    }

    let stored_url = store.get(KEY_SERVER_URL).await?.filter(|url| !url.is_empty());
    let Some(server_url) = stored_url.or_else(|| context.session.settings().web_server_url) else {
        return Ok(None);
    };
    let (jellyfin, server) = server_access(context, &server_url, token).await?;
    let server_id = user.raw.get("ServerId").and_then(Value::as_str).map(str::to_owned);
    Ok(Some(Session {
        mode: SessionMode::Server,
        user,
        jellyfin,
        server: Some(server),
        server_id,
    }))
}

/// Écrit la session sous les clés d'aujourd'hui.
pub async fn save(context: &CoreContext, session: &Session) -> Result<(), HostError> {
    let store = &context.services.store;
    match &session.jellyfin.token {
        Some(token) => store.set(KEY_TOKEN, token).await?,
        None => store.remove(KEY_TOKEN).await?,
    }
    store.set_json(KEY_USER, &session.user.raw).await?;
    remember_mode(context, session.mode).await?;
    match session.mode {
        SessionMode::Direct => {
            let record = DirectRecord {
                base_url: session.jellyfin.base_url.clone(),
                server_id: session.server_id.clone(),
                device_id: session.jellyfin.identity.device_id.clone(),
                token_mark: session.jellyfin.token.as_deref().map(token_mark),
            };
            store.set_json(KEY_DIRECT, &record).await
        }
        SessionMode::Server => store.remove(KEY_DIRECT).await,
    }
}

/// Retient le mode de la session ouverte (ou qui se ferme) : jamais effacé par la déconnexion.
pub async fn remember_mode(context: &CoreContext, mode: SessionMode) -> Result<(), HostError> {
    let value = match mode {
        SessionMode::Server => "server",
        SessionMode::Direct => "direct",
    };
    context.services.store.set(KEY_LAST_MODE, value).await
}

/// Le mode de la dernière session ouverte sur l'appareil, s'il est connu.
pub async fn last_mode(context: &CoreContext) -> Result<Option<SessionMode>, HostError> {
    Ok(match context.services.store.get(KEY_LAST_MODE).await?.as_deref() {
        Some("server") => Some(SessionMode::Server),
        Some("direct") => Some(SessionMode::Direct),
        _ => None,
    })
}

/// Efface la session (déconnexion) : le jeton, le compte, la marque du direct.
/// L'adresse du serveur et la graine de l'appareil RESTENT.
pub async fn clear(context: &CoreContext) -> Result<(), HostError> {
    let store = &context.services.store;
    store.remove(KEY_TOKEN).await?;
    store.remove(KEY_USER).await?;
    store.remove(KEY_DIRECT).await
}

/// Oublie aussi le serveur (changement de serveur) : son adresse, l'identité
/// adoptée — dérivée d'un secret PROPRE à ce serveur —, les identifiants
/// gardés et les clés héritées. La graine reste : c'est l'appareil, il ne
/// change pas de serveur.
pub async fn forget_server(context: &CoreContext) -> Result<(), HostError> {
    clear(context).await?;
    let store = &context.services.store;
    store.remove(KEY_DEVICE_ID_JF).await?;
    store.remove(KEY_SERVER_URL).await?;
    store.remove(KEY_CREDENTIALS).await?;
    for key in LEGACY_KEYS {
        store.remove(key).await?;
    }
    Ok(())
}
