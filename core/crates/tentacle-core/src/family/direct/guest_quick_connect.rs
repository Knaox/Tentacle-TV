//! Ouvrir un invité sur un AUTRE appareil, sans mot de passe : l'appareil
//! demande un code Quick Connect sous l'identité qu'il donne à l'invité, un
//! ADMINISTRATEUR de Jellyfin connecté sur l'appareil l'autorise AU NOM de
//! l'invité (`/QuickConnect/Authorize?userId=…`, refusé à tout compte simple),
//! et l'appareil reçoit le jeton de l'invité.
//!
//! Mesuré au banc (Jellyfin 10.11.11, 13/11) : les jetons de l'invité sur ses
//! autres appareils restent valides — contrairement à un mot de passe reposé
//! par l'administrateur, qui les révoque tous. Quick Connect fermé sur ce
//! Jellyfin : refus `family.direct_quick_connect_off` (l'écran dit de l'ouvrir).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::guest_account::{AuthResult, guest_identity, keep_guest_session};
use super::remote::{Speaker, family_refusal};
use crate::accounts::direct::AccountRef;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinError, JellyfinRequest};

/// Quick Connect est fermé sur ce Jellyfin : un invité ne s'ouvre pas sur un nouvel appareil.
pub const REFUSAL_QUICK_CONNECT_OFF: &str = "family.direct_quick_connect_off";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Initiated {
    code: String,
    secret: String,
}

/// Le jeton de l'invité sur CET appareil, par Quick Connect autorisé par `admin`.
pub(super) async fn quick_connect_guest(
    context: &CoreContext,
    admin: &Speaker,
    guest: &AccountRef,
    account_name: &str,
) -> Result<Value, Refusal> {
    let (client, device_id) = guest_identity(context, &admin.account.server_url, account_name).await?;
    let initiated = match client
        .fetch::<Initiated>(JellyfinRequest::post("/QuickConnect/Initiate"))
        .await
    {
        Ok(initiated) => initiated,
        Err(JellyfinError::Unauthorized | JellyfinError::Forbidden | JellyfinError::NotFound) => {
            return Err(Refusal(REFUSAL_QUICK_CONNECT_OFF));
        }
        Err(error) => return Err(family_refusal(error)),
    };
    let authorize = JellyfinRequest::post("/QuickConnect/Authorize")
        .query("code", initiated.code)
        .query("userId", guest.user_id.clone());
    admin.client.execute(authorize).await.map_err(family_refusal)?;
    let request =
        JellyfinRequest::post("/Users/AuthenticateWithQuickConnect").json(&json!({ "Secret": initiated.secret }));
    let result = client.fetch::<AuthResult>(request).await.map_err(family_refusal)?;
    keep_guest_session(context, guest, device_id, result).await
}
