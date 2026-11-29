//! Le code PIN d'un INVITÉ, posé par qui le gère (le propriétaire, un parent,
//! le membre qui l'a créé) — sans le code actuel, comme avec un serveur. Il
//! suit l'invité sur tous les appareils (`accounts::direct::pin_sync`, écrit
//! par le jeton de l'invité).

use super::gestures::{NOT_FOUND, NOT_OWNER};
use super::handle::view_of;
use super::locate::Located;
use super::mint::mint_guest;
use crate::accounts::direct::pin_sync::push_pin;
use crate::accounts::direct::{
    AccountRef, DEVICE_ACCOUNTS_KEY, LocalPin, PinHasher, ScryptPinHasher, write_device_accounts,
};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::rights::can_manage_guest;
use crate::family::rules::is_valid_pin_text;

/// Pose (`next`) ou retire (rien) le code d'un invité de la famille du compte ouvert.
pub(super) async fn set_guest_pin(
    context: &CoreContext,
    located: &Located,
    user_id: &str,
    next: Option<&str>,
    now: i64,
) -> Result<(), Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    let guest = document.guest(user_id).ok_or(NOT_FOUND)?;
    let view = view_of(context, located).await?;
    if !can_manage_guest(&view.rights, Some(&guest.created_by), &located.actor.user_id) {
        return Err(NOT_OWNER);
    }
    if next.is_some_and(|pin| !is_valid_pin_text(pin)) {
        return Err(Refusal("family.pin_format"));
    }
    let reference = AccountRef {
        server_id: document.server_id.clone(),
        user_id: user_id.to_owned(),
    };
    // Son jeton : sur l'appareil, sinon fabriqué ici par un administrateur.
    let mut accounts = match located.accounts.find(&reference) {
        Some(known) if known.signed_in => located.accounts.clone(),
        _ => mint_guest(context, located.accounts.clone(), document, user_id).await?,
    };
    let hasher = ScryptPinHasher::new(context.random.clone());
    let known = accounts.find_mut(&reference).ok_or(NOT_FOUND)?;
    known.pin = next.map(|pin| LocalPin {
        verifier: hasher.seal(pin),
        attempts: None,
    });
    known.pin_set_at = Some(now);
    let pushed = known.clone();
    context
        .services
        .store
        .set(DEVICE_ACCOUNTS_KEY, &write_device_accounts(&accounts))
        .await
        .map_err(|error| Refusal(error.code()))?;
    push_pin(context, &pushed).await;
    Ok(())
}
