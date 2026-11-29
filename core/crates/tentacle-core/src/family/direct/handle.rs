//! L'aiguillage de la Famille sans serveur : chaque geste relit la famille
//! (`locate`), l'applique, puis rend la VUE à jour — l'écran n'a rien à recalculer.

use super::cache::load_cache;
use super::locate::{Located, locate};
use super::view::{FamilyView, ViewInput, family_view};
use super::{DirectFamilyIntent, gestures, guest_pin, guests};
use crate::accounts::direct::{DEVICE_ACCOUNTS_KEY, DeviceAccount, read_device_accounts};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::rules::same_user_id;

/// La vue d'après ce que l'appareil sait.
pub(super) async fn view_of(context: &CoreContext, located: &Located) -> Result<FamilyView, Refusal> {
    let cache = load_cache(context).await?;
    let input = ViewInput {
        actor: &located.actor,
        accounts: &located.accounts,
        document: located.document.as_ref(),
        source: located.source,
        writable: located.writer.is_some(),
        linked: located.link.is_some(),
        nearby: cache.of_server(&located.actor.server_id),
    };
    let mut view = family_view(&input);
    // F-17 : la photo d'une personne ABSENTE de l'appareil se relit dans l'annuaire de son Jellyfin
    // (`accounts::direct::people`) — l'étiquette du document date de son entrée dans la famille.
    if view.profiles.iter().any(|tile| !tile.on_device) {
        let known = crate::accounts::direct::people::people(context).await;
        for tile in view.profiles.iter_mut().filter(|tile| !tile.on_device) {
            if let Some(person) = known.iter().find(|person| same_user_id(&person.id, &tile.user_id)) {
                tile.image_tag.clone_from(&person.image_tag);
            }
        }
    }
    Ok(view)
}

/// Un compte de l'appareil, relu (un geste peut l'avoir ajouté).
pub(super) async fn device_account(
    context: &CoreContext,
    server_id: &str,
    user_id: &str,
) -> Result<Option<DeviceAccount>, Refusal> {
    let raw = context
        .services
        .store
        .get(DEVICE_ACCOUNTS_KEY)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(read_device_accounts(raw.as_deref())
        .accounts
        .into_iter()
        .find(|account| same_user_id(&account.server_id, server_id) && same_user_id(&account.user_id, user_id)))
}

fn french(lang: Option<&str>) -> bool {
    lang.is_some_and(|lang| lang.to_ascii_lowercase().starts_with("fr"))
}

pub(crate) async fn handle_direct_family(
    context: &CoreContext,
    intent: DirectFamilyIntent,
) -> Result<FamilyView, Refusal> {
    let now = context.now_ms();
    let located = locate(context).await?;
    match intent {
        DirectFamilyIntent::DirectFamily => return view_of(context, &located).await,
        DirectFamilyIntent::DirectFamilyFound => {
            gestures::found(context, &located, now).await?;
        }
        DirectFamilyIntent::DirectFamilyJoin { owner } => {
            gestures::join(context, &located, &owner, now).await?;
        }
        DirectFamilyIntent::DirectFamilyLeave => gestures::leave(context, &located, now).await?,
        DirectFamilyIntent::DirectFamilyRemoveMember { user_id } => {
            gestures::remove_member(context, &located, &user_id, now).await?;
        }
        DirectFamilyIntent::DirectFamilySetMember {
            user_id,
            parent,
            rights,
        } => {
            gestures::set_member(context, &located, &user_id, parent, rights, now).await?;
        }
        DirectFamilyIntent::DirectFamilyCreateGuest { name, lang, color } => {
            let french = french(lang.as_deref());
            guests::create_guest(context, &located, &name, color.as_deref(), french, now).await?;
        }
        DirectFamilyIntent::DirectFamilyRemoveGuest { user_id } => {
            guests::remove_guest(context, &located, &user_id, now).await?;
        }
        DirectFamilyIntent::DirectFamilyBringGuest { user_id } => {
            guests::bring_guest(context, &located, &user_id).await?;
        }
        DirectFamilyIntent::DirectFamilySetGuestPin { user_id, next } => {
            guest_pin::set_guest_pin(context, &located, &user_id, next.as_deref(), now).await?;
        }
        DirectFamilyIntent::DirectFamilyDissolve => guests::dissolve(context, &located).await?,
    }
    // Le geste a changé la famille : la vue se relit.
    let located = locate(context).await?;
    view_of(context, &located).await
}
