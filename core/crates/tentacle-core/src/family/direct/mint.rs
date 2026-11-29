//! Rendre un invité OUVRABLE sur cet appareil — depuis « Qui regarde ? » ou
//! Réglages › Famille. L'appareil n'a pas son jeton : un ADMINISTRATEUR de
//! Jellyfin connecté sur l'appareil autorise pour lui un code Quick Connect
//! (`guest_quick_connect`) ; le jeton va au coffre. Aucun mot de passe : en
//! reposer un révoquerait l'invité sur ses autres appareils.

use serde_json::Value;

use super::document::{FamilyDocument, Guest};
use super::guest_account::{GuestStanding, guest_standing};
use super::guest_quick_connect::quick_connect_guest;
use super::remote::Speaker;
use crate::accounts::direct::pin_sync::pull_pins;
use crate::accounts::direct::{AccountRef, DEVICE_ACCOUNTS_KEY, DeviceAccount, DeviceAccounts, write_device_accounts};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::rules::same_user_id;

/// Ouvrir un invité absent de l'appareil demande un administrateur de Jellyfin connecté ici.
pub const REFUSAL_GUEST_NEEDS_ADMIN_HERE: &str = "family.direct_guest_needs_admin";

/// Un administrateur de Jellyfin connecté sur l'appareil, sur ce serveur.
pub(super) async fn admin_here(
    context: &CoreContext,
    accounts: &DeviceAccounts,
    server_id: &str,
) -> Result<Option<Speaker>, Refusal> {
    for account in accounts
        .accounts
        .iter()
        .filter(|account| account.signed_in && account.is_administrator && same_user_id(&account.server_id, server_id))
    {
        if let Some(speaker) = Speaker::of(context, account).await? {
            return Ok(Some(speaker));
        }
    }
    Ok(None)
}

/// L'invité devient un compte de l'appareil (son jeton est déjà au coffre) ; rend le document suivant.
pub(super) async fn add_device_guest(
    context: &CoreContext,
    mut accounts: DeviceAccounts,
    server: (&str, &str),
    guest: &Guest,
    user: &Value,
    now: i64,
) -> Result<DeviceAccounts, Refusal> {
    let (server_id, server_url) = server;
    let reference = AccountRef {
        server_id: server_id.to_owned(),
        user_id: guest.person.user_id.clone(),
    };
    accounts.accounts.retain(|account| account.key() != reference.key());
    accounts.accounts.push(DeviceAccount {
        server_id: reference.server_id,
        server_url: server_url.to_owned(),
        user_id: reference.user_id,
        name: guest.person.name.clone(),
        image_tag: user.get("PrimaryImageTag").and_then(Value::as_str).map(str::to_owned),
        is_administrator: false,
        added_at: now,
        last_used_at: now,
        pin: None,
        pin_set_at: None,
        signed_in: true,
    });
    save_accounts(context, &accounts).await?;
    Ok(accounts)
}

/// Fabrique sur cet appareil le jeton d'un invité de `document` ; rend le
/// document des comptes suivant (l'invité y est, connecté).
pub async fn mint_guest(
    context: &CoreContext,
    accounts: DeviceAccounts,
    document: &FamilyDocument,
    user_id: &str,
) -> Result<DeviceAccounts, Refusal> {
    let guest = document.guest(user_id).ok_or(Refusal("family.not_found"))?;
    let admin = admin_here(context, &accounts, &document.server_id)
        .await?
        .ok_or(Refusal(REFUSAL_GUEST_NEEDS_ADMIN_HERE))?;
    let reference = AccountRef {
        server_id: document.server_id.clone(),
        user_id: user_id.to_owned(),
    };
    // L'administrateur n'agit que pour un VRAI compte invité (`guest_standing`).
    if guest_standing(&admin, guest).await? == GuestStanding::Gone {
        return Err(Refusal("family.not_found"));
    }
    let server_url = admin.account.server_url.clone();
    let user = quick_connect_guest(context, &admin, &reference, &guest.account_name).await?;
    let now = context.now_ms();
    let mut accounts =
        add_device_guest(context, accounts, (&document.server_id, &server_url), guest, &user, now).await?;
    // Son code PIN suit le profil : relu chez Jellyfin avant qu'il ne s'ouvre ici.
    if pull_pins(context, &mut accounts).await {
        save_accounts(context, &accounts).await?;
    }
    Ok(accounts)
}

async fn save_accounts(context: &CoreContext, accounts: &DeviceAccounts) -> Result<(), Refusal> {
    context
        .services
        .store
        .set(DEVICE_ACCOUNTS_KEY, &write_device_accounts(accounts))
        .await
        .map_err(|error| Refusal(error.code()))
}
