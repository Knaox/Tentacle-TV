//! TROUVER la famille du compte ouvert sur l'appareil, et qui peut l'écrire.
//!
//! 1. Le rangement du compte ouvert : s'il y garde `tentacle.family`, c'est le
//!    propriétaire — sa famille, et c'est lui qui l'écrit.
//! 2. Sinon son lien (`tentacle.family-link`) dit le propriétaire : on lit sa
//!    famille avec le jeton du propriétaire s'il est sur l'appareil, sinon avec
//!    celui d'un ADMINISTRATEUR de Jellyfin de l'appareil (même serveur).
//! 3. Personne ne peut la lire d'ici : la copie du lien, sinon la dernière
//!    composition que l'appareil a gardée (`cache`). Jellyfin injoignable : idem.
//!
//! Chaque lecture fraîche est retenue par l'appareil (`tentacle_direct_family`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::cache::{load_cache, save_cache};
use super::document::{FAMILY_DOCUMENT, FAMILY_LINK_DOCUMENT, FamilyDocument, FamilyLink, read_family, read_link};
use super::remote::Speaker;
use crate::accounts::direct::{DeviceAccount, DeviceAccounts, REFUSAL_DIRECT_ONLY, read_device_accounts};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::rules::same_user_id;
use crate::session::SessionMode;

/// D'où vient la composition montrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DirectFamilySource")]
pub enum FamilySource {
    /// Lue à l'instant chez Jellyfin.
    Live,
    /// La copie gardée dans le lien du compte (le propriétaire n'est pas lisible d'ici).
    Snapshot,
    /// La dernière que l'appareil a vue (Jellyfin injoignable).
    Cache,
}

/// Ce que l'appareil sait de la famille du compte ouvert.
pub(super) struct Located {
    /// Le compte ouvert (la session directe en cours).
    pub actor: DeviceAccount,
    pub accounts: DeviceAccounts,
    pub document: Option<FamilyDocument>,
    pub source: Option<FamilySource>,
    /// Le lien du compte ouvert (rien : il n'est d'aucune famille, ou il en est propriétaire).
    pub link: Option<FamilyLink>,
    /// Un compte de l'appareil qui peut ÉCRIRE la famille : le propriétaire, ou un administrateur.
    pub writer: Option<Speaker>,
    /// Le compte ouvert, prêt à parler à Jellyfin (rien : son jeton manque).
    pub speaker: Option<Speaker>,
}

async fn device_accounts(context: &CoreContext) -> Result<DeviceAccounts, Refusal> {
    let raw = context
        .services
        .store
        .get(crate::accounts::direct::DEVICE_ACCOUNTS_KEY)
        .await
        .map_err(|error| Refusal(error.code()))?;
    Ok(read_device_accounts(raw.as_deref()))
}

/// Un compte de l'appareil qui peut écrire la famille de `owner_id` : lui d'abord, sinon un administrateur.
pub(super) async fn writer_for(
    context: &CoreContext,
    accounts: &DeviceAccounts,
    server_id: &str,
    owner_id: &str,
) -> Result<Option<Speaker>, Refusal> {
    let same_server = |account: &&DeviceAccount| same_user_id(&account.server_id, server_id) && account.signed_in;
    let owner = accounts
        .accounts
        .iter()
        .filter(same_server)
        .find(|account| same_user_id(&account.user_id, owner_id));
    if let Some(owner) = owner
        && let Some(speaker) = Speaker::of(context, owner).await?
    {
        return Ok(Some(speaker));
    }
    for admin in accounts
        .accounts
        .iter()
        .filter(same_server)
        .filter(|a| a.is_administrator)
    {
        if let Some(speaker) = Speaker::of(context, admin).await? {
            return Ok(Some(speaker));
        }
    }
    Ok(None)
}

/// Le rangement du propriétaire lu par l'écrivain : sa famille (rien : dissoute), ou `Err` (injoignable).
async fn read_owner(writer: &Speaker, owner_id: &str) -> Result<Option<FamilyDocument>, ()> {
    let owner = (!same_user_id(&writer.account.user_id, owner_id)).then_some(owner_id);
    match writer.read(owner, FAMILY_DOCUMENT).await {
        Ok(raw) => Ok(read_family(raw.as_ref()).filter(|doc| same_user_id(&doc.owner.user_id, owner_id))),
        Err(_) => Err(()),
    }
}

/// La famille du compte ouvert. Refus `accounts_direct_only` hors du mode direct.
pub(super) async fn locate(context: &CoreContext) -> Result<Located, Refusal> {
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if session.mode != SessionMode::Direct {
        return Err(Refusal(REFUSAL_DIRECT_ONLY));
    }
    let accounts = device_accounts(context).await?;
    let actor = accounts.active_account().cloned().ok_or(Refusal("no_session"))?;
    let speaker = Speaker::of(context, &actor).await?;
    let mut cache = load_cache(context).await?;
    let mut located = Located {
        document: None,
        source: None,
        link: None,
        writer: None,
        speaker: None,
        actor: actor.clone(),
        accounts: accounts.clone(),
    };
    // Le rangement du compte ouvert : sa famille (propriétaire) ou son lien.
    let drawer = match &speaker {
        Some(speaker) => speaker.drawer(None).await.ok(),
        None => None,
    };
    if let Some(drawer) = &drawer {
        let own = read_family(crate::accounts::direct::read_account_pref(drawer, FAMILY_DOCUMENT).as_ref())
            .filter(|doc| same_user_id(&doc.owner.user_id, &actor.user_id));
        if let Some(own) = own {
            cache.keep(&own);
            save_cache(context, &cache).await?;
            located.document = Some(own);
            located.source = Some(FamilySource::Live);
            located.writer = Speaker::of(context, &actor).await?;
            located.speaker = speaker;
            return Ok(located);
        }
        located.link = read_link(crate::accounts::direct::read_account_pref(drawer, FAMILY_LINK_DOCUMENT).as_ref());
    }
    let online = drawer.is_some();
    if let Some(link) = located.link.clone() {
        located.writer = writer_for(context, &accounts, &link.server_id, &link.owner_id).await?;
        let read = match &located.writer {
            Some(writer) => Some(read_owner(writer, &link.owner_id).await),
            None => None,
        };
        match read {
            Some(Ok(Some(document))) if document.kind_of(&actor.user_id).is_some() => {
                cache.keep(&document);
                located.document = Some(document);
                located.source = Some(FamilySource::Live);
            }
            // Lue À L'INSTANT, la famille n'existe plus (dissoute) ou ne compte plus ce compte
            // (retiré pendant son absence) : son lien est PÉRIMÉ. Il s'efface — son propre jeton
            // suffit —, sinon le compte restait d'une famille qu'il ne voit plus : ni créer, ni
            // rejoindre, ni quitter (F-24).
            Some(Ok(gone)) => {
                match &gone {
                    Some(document) => cache.keep(document),
                    None => cache.forget(&link.server_id, &link.owner_id),
                }
                let cleared = match &speaker {
                    Some(speaker) => speaker.write(None, FAMILY_LINK_DOCUMENT, None).await.is_ok(),
                    None => false,
                };
                if cleared {
                    located.link = None;
                }
                located.writer = None;
            }
            // Personne ne peut la lire d'ici (ou Jellyfin se tait) : la copie du lien.
            Some(Err(())) | None => {
                located.document = link.snapshot.clone();
                located.source = located.document.as_ref().map(|_| FamilySource::Snapshot);
            }
        }
        save_cache(context, &cache).await?;
    } else if !online {
        // Hors ligne : la dernière composition où figure ce compte.
        located.document = cache.family_of(&actor.server_id, &actor.user_id).cloned();
        located.source = located.document.as_ref().map(|_| FamilySource::Cache);
    }
    located.speaker = speaker;
    Ok(located)
}
