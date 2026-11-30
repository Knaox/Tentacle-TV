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
//! Côté APPAREIL DÉJÀ CONNECTÉ (une session personnelle, sur un serveur) :
//! - `entry` : la fonction existe-t-elle ici, et pour quelles sessions ;
//! - `lookup` : un code tapé ou le lien d'un QR → ce qu'on s'apprête à valider ;
//! - `approve`, `deny`, puis `sessions` et `revoke` (`approve.rs`) ;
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
mod offer;
pub mod qr;
mod relay;
mod settings;
mod start;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use approve::{RapidApproval, RapidEntry, RapidLookup, RapidRequest, RapidSession};
pub use codes::{RapidLink, RapidVia};
pub use discover::{RAPID_DISCOVERY_PORT, RapidServer, RapidServers};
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
    /// L'écran du code est quitté : on arrête de relever.
    Cancel,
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
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum RapidEvent {
    /// La demande a abouti, a été refusée, a expiré ou a échoué.
    State { state: RapidState },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum RapidAnswer {
    Discover(RapidServers),
    Offer(bool),
    Start(RapidCode),
    Cancel(()),
    Entry(RapidEntry),
    Lookup(RapidLookup),
    Approve(RapidApproval),
    Deny(RapidApproval),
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
        RapidIntent::Entry => RapidAnswer::Entry(approve::entry(context).await?),
        RapidIntent::Lookup { input } => RapidAnswer::Lookup(approve::lookup(context, &input).await?),
        RapidIntent::Approve { request_id } => {
            RapidAnswer::Approve(approve::decide(context, "approve", &request_id).await?)
        }
        RapidIntent::Deny { request_id } => RapidAnswer::Deny(approve::decide(context, "deny", &request_id).await?),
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
