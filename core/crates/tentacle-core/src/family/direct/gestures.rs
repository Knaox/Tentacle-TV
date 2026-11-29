//! Les GESTES de la Famille sans serveur : fonder, rejoindre, quitter, retirer
//! un membre, régler ses droits, dissoudre. L'acteur est TOUJOURS le compte
//! ouvert sur l'appareil (jamais un identifiant venu du client) ; chaque geste
//! relit la famille chez Jellyfin juste avant d'écrire (`locate`).

use serde_json::Value;

use super::cache::{load_cache, save_cache};
use super::document::{FAMILY_DOCUMENT, FAMILY_LINK_DOCUMENT, FamilyDocument, Member, Person};
use super::locate::{Located, writer_for};
use super::remote::{Speaker, family_refusal};
use crate::accounts::direct::{AccountRef, DeviceAccount};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::contract::{FamilyMemberRights, FamilyProfileKind};
use crate::family::rules::{capacity_error, same_user_id};

pub(super) const NOT_FOUND: Refusal = Refusal("family.not_found");
pub(super) const NOT_OWNER: Refusal = Refusal("family.not_owner");
/// Personne sur l'appareil ne peut écrire la famille (ni le propriétaire, ni un administrateur de Jellyfin).
pub const REFUSAL_FAMILY_READ_ONLY: &str = "family.direct_read_only";
/// Le compte ouvert n'a pas son jeton sur l'appareil.
pub const REFUSAL_FAMILY_NO_TOKEN: &str = "family.direct_no_token";

fn person_of(account: &DeviceAccount, now: i64) -> Person {
    Person {
        user_id: account.user_id.clone(),
        name: account.name.clone(),
        image_tag: account.image_tag.clone(),
        since: now,
        color: None,
    }
}

fn speaker(located: &Located) -> Result<&Speaker, Refusal> {
    located.speaker.as_ref().ok_or(Refusal(REFUSAL_FAMILY_NO_TOKEN))
}

/// Écrit la famille chez son propriétaire, par l'écrivain (lui, ou un administrateur).
pub(super) async fn write_family(writer: &Speaker, document: &FamilyDocument) -> Result<(), Refusal> {
    let owner = (!same_user_id(&writer.account.user_id, &document.owner.user_id)).then_some(&*document.owner.user_id);
    let value = serde_json::to_value(document).map_err(|_| Refusal("internal"))?;
    writer
        .write(owner, FAMILY_DOCUMENT, Some(&value))
        .await
        .map_err(family_refusal)
}

/// Efface la famille chez son propriétaire (dissolution).
pub(super) async fn clear_family(writer: &Speaker, document: &FamilyDocument) -> Result<(), Refusal> {
    let owner = (!same_user_id(&writer.account.user_id, &document.owner.user_id)).then_some(&*document.owner.user_id);
    writer.write(owner, FAMILY_DOCUMENT, None).await.map_err(family_refusal)
}

/// Écrit (ou efface) le lien d'une personne, par SON jeton. Au mieux : une
/// personne dont l'appareil n'a pas le jeton garde son lien jusqu'à sa prochaine lecture.
pub(super) async fn write_link(
    context: &CoreContext,
    located: &Located,
    user_id: &str,
    link: Option<&Value>,
) -> Result<(), Refusal> {
    let Some(account) = located.accounts.accounts.iter().find(|account| {
        same_user_id(&account.user_id, user_id) && same_user_id(&account.server_id, &located.actor.server_id)
    }) else {
        return Ok(());
    };
    if let Some(speaker) = Speaker::of(context, account).await? {
        speaker
            .write(None, FAMILY_LINK_DOCUMENT, link)
            .await
            .map_err(family_refusal)?;
    }
    Ok(())
}

/// La famille retenue par l'appareil après un geste, et sa copie dans le lien des présents (`spread`).
pub(super) async fn remember(context: &CoreContext, document: &FamilyDocument) -> Result<(), Refusal> {
    let mut cache = load_cache(context).await?;
    cache.keep(document);
    save_cache(context, &cache).await?;
    super::spread::spread_links(context, document).await;
    Ok(())
}

fn writer(located: &Located) -> Result<&Speaker, Refusal> {
    located.writer.as_ref().ok_or(Refusal(REFUSAL_FAMILY_READ_ONLY))
}

/// La famille dont le compte ouvert est le propriétaire, et qui peut l'écrire.
fn owned(located: &Located) -> Result<(&FamilyDocument, &Speaker), Refusal> {
    let document = located.document.as_ref().ok_or(NOT_FOUND)?;
    match document.kind_of(&located.actor.user_id) {
        Some(FamilyProfileKind::Owner) => Ok((document, writer(located)?)),
        Some(_) => Err(NOT_OWNER),
        None => Err(NOT_FOUND),
    }
}

/// « Créer ma famille » : le compte ouvert en devient le propriétaire.
pub(super) async fn found(context: &CoreContext, located: &Located, now: i64) -> Result<FamilyDocument, Refusal> {
    if located.document.is_some() || located.link.is_some() {
        return Err(Refusal("family.already_in_family"));
    }
    let speaker = speaker(located)?;
    let document = FamilyDocument::founded(&located.actor.server_id, person_of(&located.actor, now), now);
    write_family(speaker, &document).await?;
    remember(context, &document).await?;
    Ok(document)
}

/// Le compte ouvert REJOINT la famille d'un propriétaire connecté sur cet
/// appareil : il s'y est connecté lui-même (preuve), et il accepte (consentement).
pub(super) async fn join(
    context: &CoreContext,
    located: &Located,
    owner: &AccountRef,
    now: i64,
) -> Result<FamilyDocument, Refusal> {
    if located.document.is_some() || located.link.is_some() {
        return Err(Refusal("family.already_in_family"));
    }
    if !same_user_id(&owner.server_id, &located.actor.server_id) {
        return Err(NOT_FOUND);
    }
    let owner_speaker = writer_for(context, &located.accounts, &owner.server_id, &owner.user_id)
        .await?
        .filter(|speaker| same_user_id(&speaker.account.user_id, &owner.user_id))
        .ok_or(NOT_FOUND)?;
    let raw = owner_speaker
        .read(None, FAMILY_DOCUMENT)
        .await
        .map_err(family_refusal)?;
    let document = super::document::read_family(raw.as_ref()).ok_or(NOT_FOUND)?;
    if document.kind_of(&located.actor.user_id).is_some() {
        return Err(Refusal("family.already_member"));
    }
    if let Some(code) = capacity_error(FamilyProfileKind::Member, &document.counts()) {
        return Err(Refusal(code));
    }
    let mut next = document;
    next.members.push(Member {
        person: person_of(&located.actor, now),
        parent: false,
        rights: FamilyMemberRights::default(),
    });
    let next = next.touched(now);
    write_family(&owner_speaker, &next).await?;
    let link = serde_json::to_value(next.link_for(FamilyProfileKind::Member, now)).map_err(|_| Refusal("internal"))?;
    speaker(located)?
        .write(None, FAMILY_LINK_DOCUMENT, Some(&link))
        .await
        .map_err(family_refusal)?;
    remember(context, &next).await?;
    Ok(next)
}

/// Un membre QUITTE la famille : son lien s'efface (son jeton suffit) ; la
/// famille se met à jour si un écrivain est sur l'appareil, sinon au prochain
/// passage du propriétaire (son appareil verra le membre sans lien).
pub(super) async fn leave(context: &CoreContext, located: &Located, now: i64) -> Result<(), Refusal> {
    let document = located.document.as_ref();
    match document.and_then(|document| document.kind_of(&located.actor.user_id)) {
        Some(FamilyProfileKind::Owner) => return Err(Refusal("family.owner_must_dissolve")),
        Some(FamilyProfileKind::Guest) => return Err(Refusal("family.guest_account")),
        // Un membre a toujours son lien : sans lien, il n'est d'aucune famille.
        _ if located.link.is_none() => return Err(NOT_FOUND),
        _ => {}
    }
    speaker(located)?
        .write(None, FAMILY_LINK_DOCUMENT, None)
        .await
        .map_err(family_refusal)?;
    if let (Some(document), Some(writer)) = (document, located.writer.as_ref()) {
        let mut next = document.clone();
        next.members
            .retain(|member| !same_user_id(&member.person.user_id, &located.actor.user_id));
        let next = next.touched(now);
        write_family(writer, &next).await?;
        remember(context, &next).await?;
    } else if let Some(document) = document {
        // Sans écrivain ici : la copie de l'appareil, elle, ne compte plus ce compte.
        let mut copy = document.clone();
        copy.members
            .retain(|member| !same_user_id(&member.person.user_id, &located.actor.user_id));
        let mut cache = load_cache(context).await?;
        cache.keep(&copy);
        save_cache(context, &cache).await?;
    }
    Ok(())
}

/// Le propriétaire RETIRE un membre : la famille l'oublie, et son lien s'efface
/// si l'appareil tient son jeton.
pub(super) async fn remove_member(
    context: &CoreContext,
    located: &Located,
    user_id: &str,
    now: i64,
) -> Result<FamilyDocument, Refusal> {
    let (document, writer) = owned(located)?;
    document.member(user_id).ok_or(NOT_FOUND)?;
    let mut next = document.clone();
    next.members
        .retain(|member| !same_user_id(&member.person.user_id, user_id));
    let next = next.touched(now);
    write_family(writer, &next).await?;
    write_link(context, located, user_id, None).await?;
    remember(context, &next).await?;
    Ok(next)
}

/// Le propriétaire règle UN membre : parent, droit de créer des invités.
pub(super) async fn set_member(
    context: &CoreContext,
    located: &Located,
    user_id: &str,
    parent: Option<bool>,
    rights: Option<FamilyMemberRights>,
    now: i64,
) -> Result<FamilyDocument, Refusal> {
    let (document, writer) = owned(located)?;
    let mut next = document.clone();
    let member = next
        .members
        .iter_mut()
        .find(|member| same_user_id(&member.person.user_id, user_id))
        .ok_or(NOT_FOUND)?;
    if let Some(parent) = parent {
        member.parent = parent;
    }
    if let Some(rights) = rights {
        member.rights = rights;
    }
    let next = next.touched(now);
    write_family(writer, &next).await?;
    remember(context, &next).await?;
    Ok(next)
}
