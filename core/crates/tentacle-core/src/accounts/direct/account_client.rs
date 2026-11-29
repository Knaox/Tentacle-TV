//! Parler à Jellyfin AU NOM d'un compte de l'appareil — pas forcément celui
//! de la session en cours. La Famille sans serveur en a besoin : le document
//! de la famille s'écrit avec le jeton du PROPRIÉTAIRE, le PIN d'un invité
//! avec le jeton de l'invité, alors qu'un autre profil est ouvert.
//!
//! Le jeton se lit au coffre (`session_link`). Ses 401 ne comptent PAS pour la
//! session en cours : chaque client a son propre guet.

use serde_json::Value;

use super::jellyfin_prefs::{ACCOUNT_PREFS_CLIENT, ACCOUNT_PREFS_PATH, account_pref_write_body};
use super::model::DeviceAccount;
use super::session_link::{access_of, read_secret};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{AuthWatch, JellyfinClient, JellyfinError, JellyfinRequest};

/// Le client Jellyfin d'un compte de l'appareil ; rien si l'appareil n'a pas
/// (ou plus) son jeton — déconnecté, ou jamais connecté ici.
pub async fn account_client(context: &CoreContext, account: &DeviceAccount) -> Result<Option<JellyfinClient>, Refusal> {
    if !account.signed_in {
        return Ok(None);
    }
    let Some(secret) = read_secret(context, &account.reference()).await? else {
        return Ok(None);
    };
    let access = access_of(context, account, &secret).await?;
    Ok(Some(JellyfinClient::new(context, access, AuthWatch::default())))
}

/// Le rangement `tentacle` du compte `user_id` (le sien, ou celui d'un autre si
/// le jeton est celui d'un administrateur), tel que Jellyfin le rend.
pub async fn account_drawer(client: &JellyfinClient, user_id: &str) -> Result<Value, JellyfinError> {
    client
        .get(
            ACCOUNT_PREFS_PATH,
            &[("userId", user_id), ("client", ACCOUNT_PREFS_CLIENT)],
        )
        .await
}

/// Écrit (ou retire, `None`) UN document du rangement de `user_id`, à partir de
/// ce qu'on vient d'y lire (écrire remplace tout le rangement).
pub async fn write_account_doc(
    client: &JellyfinClient,
    user_id: &str,
    name: &str,
    value: Option<&Value>,
) -> Result<(), JellyfinError> {
    let body = account_pref_write_body(&account_drawer(client, user_id).await?, name, value);
    let request = JellyfinRequest::post(ACCOUNT_PREFS_PATH)
        .query("userId", user_id)
        .query("client", ACCOUNT_PREFS_CLIENT)
        .json(&body);
    client.execute(request).await
}
