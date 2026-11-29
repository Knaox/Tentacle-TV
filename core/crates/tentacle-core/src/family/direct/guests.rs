//! Les INVITÉS sans serveur : créer, retirer, ouvrir sur un appareil, et la
//! dissolution (qui les emporte). Tout exige un ADMINISTRATEUR de Jellyfin
//! connecté sur l'appareil : Jellyfin réserve la création, le mot de passe et
//! la suppression d'un compte à ses administrateurs.

use serde_json::Value;

use super::document::{FAMILY_LINK_DOCUMENT, FamilyDocument, Guest, Person};
use super::gestures::{NOT_FOUND, NOT_OWNER, remember, write_family};
use super::guest_account::{
    GuestStanding, fetch_user, guest_policy, guest_standing, policy_holds, sign_in_guest, throwaway_password,
    write_policy,
};
use super::locate::Located;
use super::mint::{add_device_guest, mint_guest};
use super::remote::{Speaker, family_refusal};
use crate::accounts::direct::{AccountRef, DEVICE_ACCOUNTS_KEY, DeviceAccounts, drop_secret, write_device_accounts};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::contract::FamilyProfileKind;
use crate::family::rights::can_manage_guest;
use crate::family::rules::{capacity_error, guest_account_name, normalize_guest_name, same_user_id};
use crate::jellyfin::{JellyfinError, JellyfinRequest};

/// Créer un invité demande un compte administrateur de Jellyfin.
pub const REFUSAL_GUESTS_NEED_ADMIN: &str = "family.direct_guests_need_admin";

async fn save_accounts(context: &CoreContext, accounts: &DeviceAccounts) -> Result<(), Refusal> {
    context
        .services
        .store
        .set(DEVICE_ACCOUNTS_KEY, &write_device_accounts(accounts))
        .await
        .map_err(|error| Refusal(error.code()))
}

/// L'administrateur qui agit : le compte ouvert s'il l'est (créer, c'est LUI
/// qui prête ses bibliothèques), sinon personne.
fn acting_admin(located: &Located) -> Result<&Speaker, Refusal> {
    located
        .speaker
        .as_ref()
        .filter(|speaker| speaker.account.is_administrator)
        .ok_or(Refusal(REFUSAL_GUESTS_NEED_ADMIN))
}

/// Crée un invité : son compte Jellyfin caché, son jeton sur cet appareil, sa place dans la famille.
pub(super) async fn create_guest(
    context: &CoreContext,
    located: &Located,
    raw_name: &str,
    color: Option<&str>,
    french: bool,
    now: i64,
) -> Result<FamilyDocument, Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    let writer = located
        .writer
        .as_ref()
        .ok_or(Refusal(super::gestures::REFUSAL_FAMILY_READ_ONLY))?;
    let admin = acting_admin(located)?;
    let view = super::handle::view_of(context, located).await?;
    if !view.rights.create_guests {
        return Err(NOT_OWNER);
    }
    if let Some(code) = capacity_error(FamilyProfileKind::Guest, &document.counts()) {
        return Err(Refusal(code));
    }
    let name = normalize_guest_name(&Value::String(raw_name.to_owned())).ok_or(Refusal("family.invalid_name"))?;
    let creator = fetch_user(admin, &admin.account.user_id).await?.policy;
    let password = throwaway_password(context);
    let mut created = None;
    for attempt in 1..=5 {
        let account_name = guest_account_name(&name, &admin.account.name, french, attempt);
        let body = serde_json::json!({ "Name": account_name, "Password": password });
        let request = JellyfinRequest::post("/Users/New").json(&body);
        match admin.client.fetch::<super::guest_account::UserDto>(request).await {
            Ok(user) if user.id.is_some() => {
                created = Some((user, account_name));
                break;
            }
            // 400 : le nom existe déjà — le rang suivant le départage.
            Err(JellyfinError::Status(400)) => {}
            Ok(_) => return Err(Refusal("family.jellyfin_refused")),
            Err(error) => return Err(family_refusal(error)),
        }
    }
    let (user, account_name) = created.ok_or(Refusal("family.jellyfin_refused"))?;
    let user_id = user.id.clone().unwrap_or_default();
    // Jamais un invité à moitié fait : tout échec ensuite supprime le compte.
    let finish = async {
        write_policy(admin, &user_id, &guest_policy(&user.policy, &creator)).await?;
        if !policy_holds(&fetch_user(admin, &user_id).await?.policy) {
            return Err(Refusal("family.jellyfin_refused"));
        }
        let reference = AccountRef {
            server_id: located.actor.server_id.clone(),
            user_id: user_id.clone(),
        };
        sign_in_guest(context, &admin.account.server_url, &reference, &account_name, &password).await
    };
    let signed = match finish.await {
        Ok(signed) => signed,
        Err(refusal) => {
            let _ = admin
                .client
                .execute(JellyfinRequest::delete(format!("/Users/{user_id}")))
                .await;
            return Err(refusal);
        }
    };
    let guest = Guest {
        person: Person {
            user_id: user_id.clone(),
            name,
            image_tag: None,
            since: now,
            // Un nom hors du contrat n'est pas gardé : la couleur de son identifiant le remplace.
            color: color
                .filter(|color| crate::family::contract::FAMILY_PROFILE_COLORS.contains(color))
                .map(str::to_owned),
        },
        created_by: located.actor.user_id.clone(),
        account_name,
    };
    let mut next = document.clone();
    next.guests.push(guest.clone());
    let next = next.touched(now);
    write_family(writer, &next).await?;
    let server = (located.actor.server_id.as_str(), located.actor.server_url.as_str());
    add_device_guest(context, located.accounts.clone(), server, &guest, &signed, now).await?;
    // Le lien de l'invité, par son propre jeton (au coffre depuis la connexion).
    if let Some(account) = super::handle::device_account(context, &located.actor.server_id, &user_id).await?
        && let Some(speaker) = Speaker::of(context, &account).await?
    {
        let link =
            serde_json::to_value(next.link_for(FamilyProfileKind::Guest, now)).map_err(|_| Refusal("internal"))?;
        speaker
            .write(None, FAMILY_LINK_DOCUMENT, Some(&link))
            .await
            .map_err(family_refusal)?;
    }
    remember(context, &next).await?;
    Ok(next)
}

/// Ouvre sur CET appareil un invité dont l'appareil n'a pas encore le jeton (`mint`).
pub(super) async fn bring_guest(context: &CoreContext, located: &Located, user_id: &str) -> Result<(), Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    mint_guest(context, located.accounts.clone(), document, user_id).await?;
    Ok(())
}

/// Retire un invité : son compte Jellyfin supprimé (sa lecture est perdue), sa place, son jeton ici.
pub(super) async fn remove_guest(
    context: &CoreContext,
    located: &Located,
    user_id: &str,
    now: i64,
) -> Result<FamilyDocument, Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    let writer = located
        .writer
        .as_ref()
        .ok_or(Refusal(super::gestures::REFUSAL_FAMILY_READ_ONLY))?;
    let guest = document.guest(user_id).ok_or(NOT_FOUND)?;
    let view = super::handle::view_of(context, located).await?;
    if !can_manage_guest(&view.rights, Some(&guest.created_by), &located.actor.user_id) {
        return Err(NOT_OWNER);
    }
    let admin = acting_admin(located)?;
    // Jamais un compte que Jellyfin ne tient pas pour cet invité (`guest_standing`) ;
    // déjà supprimé chez Jellyfin : la famille l'oublie quand même.
    if guest_standing(admin, guest).await? == GuestStanding::Verified {
        match admin
            .client
            .execute(JellyfinRequest::delete(format!("/Users/{user_id}")))
            .await
        {
            Ok(()) | Err(JellyfinError::NotFound) => {}
            Err(error) => return Err(family_refusal(error)),
        }
    }
    let mut next = document.clone();
    next.guests
        .retain(|guest| !same_user_id(&guest.person.user_id, user_id));
    let next = next.touched(now);
    write_family(writer, &next).await?;
    forget_device_accounts(context, located, &[user_id]).await?;
    remember(context, &next).await?;
    Ok(next)
}

/// Ces comptes quittent l'appareil : leur jeton au coffre, leur tuile.
async fn forget_device_accounts(context: &CoreContext, located: &Located, user_ids: &[&str]) -> Result<(), Refusal> {
    let mut accounts = located.accounts.clone();
    for user_id in user_ids {
        let reference = AccountRef {
            server_id: located.actor.server_id.clone(),
            user_id: (*user_id).to_owned(),
        };
        drop_secret(context, &reference).await?;
        accounts.accounts.retain(|account| account.key() != reference.key());
    }
    save_accounts(context, &accounts).await
}

/// Le propriétaire DISSOUT sa famille : ses invités supprimés chez Jellyfin
/// (s'il en est administrateur ; sinon ils restent, cachés), les liens effacés
/// pour les personnes dont l'appareil tient le jeton, la famille oubliée.
pub(super) async fn dissolve(context: &CoreContext, located: &Located) -> Result<(), Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    if document.kind_of(&located.actor.user_id) != Some(FamilyProfileKind::Owner) {
        return Err(NOT_OWNER);
    }
    let writer = located
        .writer
        .as_ref()
        .ok_or(Refusal(super::gestures::REFUSAL_FAMILY_READ_ONLY))?;
    if let Ok(admin) = acting_admin(located) {
        for guest in &document.guests {
            // Un identifiant que Jellyfin ne tient pas pour un invité n'est jamais supprimé.
            if matches!(guest_standing(admin, guest).await, Ok(GuestStanding::Verified)) {
                let request = JellyfinRequest::delete(format!("/Users/{}", guest.person.user_id));
                let _ = admin.client.execute(request).await;
            }
        }
        let guests: Vec<&str> = document
            .guests
            .iter()
            .map(|guest| guest.person.user_id.as_str())
            .collect();
        forget_device_accounts(context, located, &guests).await?;
    }
    for member in &document.members {
        super::gestures::write_link(context, located, &member.person.user_id, None).await?;
    }
    super::gestures::clear_family(writer, document).await?;
    let mut cache = super::cache::load_cache(context).await?;
    cache.forget(&document.server_id, &document.owner.user_id);
    super::cache::save_cache(context, &cache).await
}
