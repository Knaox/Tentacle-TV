//! Le COMPTE JELLYFIN d'un invité, sans serveur — le portage de
//! `apps/backend/src/services/family/guestAccounts.ts` avec le jeton d'un
//! ADMINISTRATEUR de Jellyfin connecté sur l'appareil, jamais une clé
//! d'administration :
//!
//! - un mot de passe FORT et aléatoire, le temps d'une connexion, puis oublié ;
//! - caché, jamais administrateur, sans suppression, téléchargement ni gestion ;
//! - les bibliothèques et restrictions de son CRÉATEUR, recopiées de sa politique ;
//! - son jeton rangé au coffre de l'appareil (`tentacle_account_token:…`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::document::Guest;
use super::remote::{Speaker, family_refusal};
use crate::accounts::direct::{AccountRef, AccountSecret, keep_secret};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{
    AuthWatch, JellyfinAccess, JellyfinClient, JellyfinError, JellyfinIdentity, JellyfinRequest, JellyfinRoute,
    direct_device_id,
};
use crate::session::device_seed;

/// Ce que l'invité reçoit de son créateur.
const COPIED_FROM_CREATOR: [&str; 20] = [
    "EnableAllFolders",
    "EnabledFolders",
    "EnableAllChannels",
    "EnabledChannels",
    "BlockedMediaFolders",
    "BlockedChannels",
    "MaxParentalRating",
    "MaxParentalSubRating",
    "BlockUnratedItems",
    "BlockedTags",
    "AllowedTags",
    "AccessSchedules",
    "EnableLiveTvAccess",
    "EnableRemoteAccess",
    "RemoteClientBitrateLimit",
    "EnableMediaPlayback",
    "EnableAudioPlaybackTranscoding",
    "EnableVideoPlaybackTranscoding",
    "EnablePlaybackRemuxing",
    "ForceRemoteSourceTranscoding",
];

/// Ce qu'un invité n'a JAMAIS, quoi qu'ait son créateur.
fn forced() -> Value {
    json!({
        "IsAdministrator": false,
        "IsHidden": true,
        "IsDisabled": false,
        "EnableContentDeletion": false,
        "EnableContentDeletionFromFolders": [],
        "EnableContentDownloading": false,
        "EnableSyncTranscoding": false,
        "EnableMediaConversion": false,
        "EnableCollectionManagement": false,
        "EnableSubtitleManagement": false,
        "EnableLyricManagement": false,
        "EnableLiveTvManagement": false,
        "EnableRemoteControlOfOtherUsers": false,
        "EnableSharedDeviceControl": false,
        "EnablePublicSharing": false,
        "SyncPlayAccess": "None",
    })
}

/// La politique de l'invité : la sienne, ce que son créateur lui prête, nos interdits. Règle PURE.
pub fn guest_policy(current: &Value, creator: &Value) -> Value {
    let mut policy: Map<String, Value> = current.as_object().cloned().unwrap_or_default();
    for field in COPIED_FROM_CREATOR {
        if let Some(value) = creator.get(field) {
            policy.insert(field.to_owned(), value.clone());
        }
    }
    if let Some(forced) = forced().as_object() {
        for (field, value) in forced {
            policy.insert(field.clone(), value.clone());
        }
    }
    Value::Object(policy)
}

/// La politique tient-elle (Jellyfin peut l'avoir ignorée) ?
pub fn policy_holds(policy: &Value) -> bool {
    policy.get("IsAdministrator") == Some(&Value::Bool(false))
        && policy.get("IsHidden") == Some(&Value::Bool(true))
        && policy.get("EnableContentDownloading") == Some(&Value::Bool(false))
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct UserDto {
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub policy: Value,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct AuthResult {
    user: Value,
    access_token: String,
    server_id: Option<String>,
}

/// Un mot de passe fort, tiré du hasard de l'hôte, jamais gardé.
pub(super) fn throwaway_password(context: &CoreContext) -> String {
    context.random.hex(64)
}

pub(super) async fn fetch_user(admin: &Speaker, user_id: &str) -> Result<UserDto, Refusal> {
    admin
        .client
        .get::<UserDto>(&format!("/Users/{user_id}"), &[])
        .await
        .map_err(family_refusal)
}

/// Ce compte n'est pas (ou plus) l'invité que le document dit : aucun geste d'administrateur pour lui.
pub const REFUSAL_GUEST_UNVERIFIED: &str = "family.direct_guest_unverified";

/// Ce que Jellyfin dit d'un compte que le document range parmi les invités.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GuestStanding {
    /// Un vrai compte invité : caché, jamais administrateur, au nom attendu.
    Verified,
    /// Jellyfin ne le connaît plus (déjà supprimé).
    Gone,
}

/// LA GARDE des gestes faits AU NOM d'un invité avec le jeton d'un administrateur
/// (ouvrir par Quick Connect, supprimer, dissoudre). Le document de famille peut
/// venir d'une source que l'administrateur n'a pas écrite (préférences d'un
/// propriétaire ordinaire, copie d'un membre, cache de l'appareil) : avant
/// d'agir, Jellyfin doit confirmer que l'identifiant désigne bien un compte
/// invité — sa politique tient (`policy_holds`) ET son nom est celui attendu.
/// Sinon `family.direct_guest_unverified`, et AUCUNE requête d'autorisation ni
/// de suppression n'est partie.
pub(super) async fn guest_standing(admin: &Speaker, guest: &Guest) -> Result<GuestStanding, Refusal> {
    let user = match admin
        .client
        .get::<UserDto>(&format!("/Users/{}", guest.person.user_id), &[])
        .await
    {
        Ok(user) => user,
        Err(JellyfinError::NotFound) => return Ok(GuestStanding::Gone),
        Err(error) => return Err(family_refusal(error)),
    };
    let named = user.name.as_deref() == Some(guest.account_name.as_str());
    if named && policy_holds(&user.policy) {
        Ok(GuestStanding::Verified)
    } else {
        Err(Refusal(REFUSAL_GUEST_UNVERIFIED))
    }
}

pub(super) async fn write_policy(admin: &Speaker, user_id: &str, policy: &Value) -> Result<(), Refusal> {
    let request = JellyfinRequest::post(format!("/Users/{user_id}/Policy")).json(policy);
    admin.client.execute(request).await.map_err(family_refusal)
}

/// Un client SANS jeton, sous l'identité d'appareil que cet appareil donne à
/// ce compte (une par compte : Jellyfin indexe ses sessions sur le `DeviceId`).
pub(super) async fn guest_identity(
    context: &CoreContext,
    server_url: &str,
    account_name: &str,
) -> Result<(JellyfinClient, String), Refusal> {
    let seed = device_seed(context).await.map_err(|error| Refusal(error.code()))?;
    let device = context.services.device().await.map_err(|error| Refusal(error.code()))?;
    let access = JellyfinAccess {
        base_url: server_url.to_owned(),
        route: JellyfinRoute::Direct,
        identity: JellyfinIdentity::new(&device, direct_device_id(&seed, account_name)),
        token: None,
        with_credentials: false,
    };
    let device_id = access.identity.device_id.clone();
    Ok((JellyfinClient::new(context, access, AuthWatch::default()), device_id))
}

/// La réponse d'une connexion réussie : le jeton de l'invité au coffre ; rend ce
/// que Jellyfin a dit du compte.
pub(super) async fn keep_guest_session(
    context: &CoreContext,
    guest: &AccountRef,
    device_id: String,
    result: AuthResult,
) -> Result<Value, Refusal> {
    let secret = AccountSecret {
        token: result.access_token,
        user: result.user.clone(),
        device_id,
        server_id: result.server_id,
    };
    keep_secret(context, guest, &secret).await?;
    Ok(result.user)
}

/// À sa CRÉATION seulement : se connecte au compte de l'invité avec son mot de
/// passe jetable (aussitôt oublié). Plus tard, sur un autre appareil, c'est Quick
/// Connect autorisé par un administrateur (`guest_quick_connect`) — jamais un
/// mot de passe reposé : Jellyfin 10.11 révoque alors tous les jetons du compte
/// (mesuré au banc le 13/11).
pub(super) async fn sign_in_guest(
    context: &CoreContext,
    server_url: &str,
    guest: &AccountRef,
    account_name: &str,
    password: &str,
) -> Result<Value, Refusal> {
    let (client, device_id) = guest_identity(context, server_url, account_name).await?;
    let request =
        JellyfinRequest::post("/Users/AuthenticateByName").json(&json!({ "Username": account_name, "Pw": password }));
    let result = client.fetch::<AuthResult>(request).await.map_err(family_refusal)?;
    keep_guest_session(context, guest, device_id, result).await
}
