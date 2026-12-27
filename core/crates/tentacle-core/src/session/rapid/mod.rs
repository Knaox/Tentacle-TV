//! LA CONNEXION RAPIDE vers un serveur Tentacle (capacité `account.quickConnect`,
//! contrat `packages/shared/src/quickConnect/quickConnectContract.ts`) — le geste
//! du Quick Connect de Jellyfin, pour tout appareil : le nouvel appareil affiche
//! un code (et son QR code), un appareil déjà connecté le valide. Une TV reçoit
//! sa session d'appareil ; un téléphone, un ordinateur une session de COMPTE.
//! Domaine `rapid` de la porte.
//!
//! Côté NOUVEL APPAREIL :
//! - `discover` : les serveurs Tentacle du réseau local (`discover.rs`) ;
//! - `offer` : ce serveur offre-t-il la connexion rapide (`offer.rs`, I-14) ;
//! - `start` : demande un code — au serveur donné, sinon au RELAIS (`start.rs`,
//!   `relay.rs`) ; la suite arrive par évènements (`rapid/state`, puis
//!   `session/changed`) ; `cancel` : l'écran du code est quitté.
//!
//! - `join` : l'autre sens, LIRE le code d'un appareil connecté (`join.rs`) ; `scan` : ce qu'est un QR code
//!   visé ; `ways` : ce que ce serveur permet, dans les deux sens.
//!
//! Côté APPAREIL DÉJÀ CONNECTÉ (une session personnelle, sur un serveur) :
//! - `entry` : la fonction existe-t-elle ici, et pour quelles sessions ;
//! - `lookup` : un code tapé ou le lien d'un QR → ce qu'on s'apprête à valider ;
//! - `approve`, `deny`, puis `sessions` et `revoke` (`approve.rs`) ;
//! - `invite`, `inviteCancel` : montrer ici un code qu'un téléphone lit (`invite.rs`) ; qui l'a lu arrive par
//!   évènement (`rapid/asked`, `rapid/inviteEnded`) et se confirme par `approve` ou `deny` ;
//! - `settings`, `saveSettings` : les réglages de l'administration (`settings.rs`).
//!
//! Trois règles, tenues ici comme au serveur : le code DÉSIGNE, un secret tiré
//! par l'appareil RETIRE (seule son empreinte part à la demande) ; rien de
//! secret dans une adresse ; une clé donnée à la demande → la session n'est
//! acceptée que SCELLÉE pour elle (`deliver.rs`).
//!
//! ⚠️ Les noms de ce fichier traversent la porte : ils ne se renomment pas.

mod approve;
pub mod codes;
mod deliver;
mod discover;
mod invite;
mod invite_link;
mod join;
mod lookup;
mod offer;
pub mod qr;
mod relay;
mod settings;
mod start;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use approve::{RapidApproval, RapidEntry, RapidRequest, RapidSession};
pub use codes::{RapidLink, RapidVia};
pub use discover::{RAPID_DISCOVERY_PORT, RapidServer, RapidServers};
pub use invite::{RapidInvite, RapidInviting};
pub use invite_link::RapidScan;
pub use join::RapidJoined;
pub use lookup::RapidLookup;
pub use offer::RapidWays;
pub use qr::{RAPID_QR_QUIET_ZONE, RapidQr};
pub use settings::{RapidSettings, RapidSwitches};

use crate::context::CoreContext;
use crate::door::Refusal;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidIntent {
    /// Les serveurs Tentacle du réseau local (2,5 s d'écoute par défaut, 8 s au plus).
    Discover {
        #[serde(default)]
        listen_ms: Option<u32>,
    },
    /// Ce serveur offre-t-il la connexion rapide (capacité déclarée, ouverte aux comptes) ?
    Offer {
        server_url: String,
    },
    /// Demande un code : à ce serveur, ou — sans adresse — au relais.
    Start {
        #[serde(default)]
        server_url: Option<String>,
    },
    /// L'écran du code est quitté : on arrête de relever (`start` comme `join`).
    Cancel,
    /// Ce que ce serveur permet à un nouvel appareil : afficher un code, lire celui d'un appareil connecté.
    Ways {
        server_url: String,
    },
    /// Ce qu'est le texte d'un QR code visé, et donc quoi en faire.
    Scan {
        text: String,
    },
    /// Lit le code d'un appareil connecté : le texte de son QR code, ou ses six chiffres et l'adresse du serveur.
    Join {
        input: String,
        #[serde(default)]
        server_url: Option<String>,
    },
    /// La connexion rapide existe-t-elle pour la session en cours ?
    Entry,
    /// Ce que l'utilisateur a tapé, ou le lien d'un QR code.
    Lookup {
        input: String,
    },
    Approve {
        request_id: String,
    },
    Deny {
        request_id: String,
    },
    /// Montre ici un code qu'un téléphone lira ; l'invitation d'avant, sur cet appareil, est fermée.
    Invite,
    /// L'écran de l'invitation est quitté : le code ne vaut plus rien.
    InviteCancel,
    /// Les sessions de compte ouvertes par code ; `all` : toutes (un administrateur).
    Sessions {
        #[serde(default)]
        all: bool,
    },
    /// Révoque une session ; la liste relue.
    Revoke {
        id: String,
    },
    /// Les réglages de l'administration (un administrateur, session personnelle).
    Settings,
    /// Change les interrupteurs donnés ; les réglages relus.
    SaveSettings {
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        account: Option<bool>,
        #[serde(default)]
        relay: Option<bool>,
    },
}

/// Le code à afficher sur le nouvel appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidCode {
    /// Six chiffres (serveur) ou huit signes (relais), tels qu'on les tape.
    pub code: String,
    pub via: RapidVia,
    /// Secondes avant expiration.
    pub expires_in: u32,
    /// Le serveur qui a donné le code (rien par le relais : on ne le connaît pas encore).
    pub server_name: Option<String>,
    /// Ce que le QR code doit dire : l'adresse du serveur, le code, la clé de l'appareil, l'identifiant du serveur.
    pub link: String,
    /// La matrice du QR code de `link`, prête à dessiner (`qr.rs`) ; `None` : lien trop long, le code seul.
    pub qr: Option<RapidQr>,
}

/// Où en est la demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RapidState {
    /// Validée : la session est ouverte (`session/changed` suit).
    Approved,
    /// « Ce n'est pas moi » : refusée par celui qui l'a vue.
    Denied,
    /// Pas validée à temps.
    Expired,
    /// Validée, mais la session n'a pas pu être remise ou gardée.
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum RapidEvent {
    /// La demande a abouti, a été refusée, a expiré ou a échoué.
    State { state: RapidState },
    /// Un appareil a lu le code montré ici : est-ce le bon ? (`approve`, `deny`.)
    Asked { request: RapidRequest },
    /// L'invitation est finie sans réponse d'ici : expirée, ou l'appareil n'attend plus.
    InviteEnded,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum RapidAnswer {
    Discover(RapidServers),
    Offer(bool),
    Start(RapidCode),
    Cancel(()),
    Ways(RapidWays),
    Scan(RapidScan),
    Join(RapidJoined),
    Entry(RapidEntry),
    Lookup(RapidLookup),
    Approve(RapidApproval),
    Deny(RapidApproval),
    Invite(RapidInviting),
    InviteCancel(()),
    Sessions(Vec<RapidSession>),
    Revoke(Vec<RapidSession>),
    Settings(RapidSettings),
    SaveSettings(RapidSettings),
}

pub async fn handle(context: &CoreContext, intent: RapidIntent) -> Result<RapidAnswer, Refusal> {
    Ok(match intent {
        RapidIntent::Discover { listen_ms } => RapidAnswer::Discover(discover::discover(context, listen_ms).await?),
        RapidIntent::Offer { server_url } => RapidAnswer::Offer(offer::offer(context, &server_url).await),
        RapidIntent::Start { server_url } => RapidAnswer::Start(start::start(context, server_url.as_deref()).await?),
        RapidIntent::Cancel => {
            context.session.set_pending(None);
            RapidAnswer::Cancel(())
        }
        RapidIntent::Ways { server_url } => RapidAnswer::Ways(offer::ways(context, &server_url).await),
        RapidIntent::Scan { text } => RapidAnswer::Scan(invite_link::scan(&text)),
        RapidIntent::Join { input, server_url } => {
            RapidAnswer::Join(join::join(context, &input, server_url.as_deref()).await?)
        }
        RapidIntent::Entry => RapidAnswer::Entry(approve::entry(context).await?),
        RapidIntent::Lookup { input } => RapidAnswer::Lookup(lookup::lookup(context, &input).await?),
        RapidIntent::Approve { request_id } => {
            RapidAnswer::Approve(approve::decide(context, "approve", &request_id).await?)
        }
        RapidIntent::Deny { request_id } => RapidAnswer::Deny(approve::decide(context, "deny", &request_id).await?),
        RapidIntent::Invite => RapidAnswer::Invite(invite::invite(context).await?),
        RapidIntent::InviteCancel => {
            invite::cancel(context).await;
            RapidAnswer::InviteCancel(())
        }
        RapidIntent::Sessions { all } => RapidAnswer::Sessions(approve::sessions(context, all).await?),
        RapidIntent::Revoke { id } => RapidAnswer::Revoke(approve::revoke(context, &id).await?),
        RapidIntent::Settings => RapidAnswer::Settings(settings::read(context).await?),
        RapidIntent::SaveSettings {
            enabled,
            account,
            relay,
        } => RapidAnswer::SaveSettings(settings::save(context, enabled, account, relay).await?),
    })
}
