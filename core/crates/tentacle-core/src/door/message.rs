//! Les MESSAGES de la porte — tout ce qui traverse entre un client et le cœur.
//!
//! Du JSON, dans les deux sens, rangé par DOMAINE :
//!
//!   intention  { "domain": "library", "type": "home", … }
//!   réponse    { "status": "ok", "domain": "library", "type": "home", "data": … }
//!              { "status": "refused", "code": "…" }
//!   évènement  { "domain": "session", "type": "serverIdentified", … }
//!
//! Chaque domaine écrit SES intentions, SES réponses et SES évènements dans
//! son dossier ; ce fichier ne fait que les rassembler et ne change pas quand
//! un domaine grandit. Une réponse porte le `domain` et le `type` de son
//! intention : c'est ce qui la type côté client (`ask`, paquet JS).
//!
//! Les types TypeScript sont GÉNÉRÉS d'ici (`ts-rs`, vers
//! `packages/core/src/generated/`). ⚠️ Les noms traversent la porte : ils ne se
//! renomment pas en silence — un client livré les lit.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::{AccountsAnswer, AccountsEvent, AccountsIntent};
use crate::admin::{AdminAnswer, AdminEvent, AdminIntent};
use crate::app_update::{AppUpdateAnswer, AppUpdateEvent, AppUpdateIntent};
use crate::appearance::{AppearanceAnswer, AppearanceIntent};
use crate::capabilities::{CapabilitiesAnswer, CapabilitiesEvent, CapabilitiesIntent};
use crate::community::{CommunityAnswer, CommunityEvent, CommunityIntent};
use crate::connectivity::{ConnectivityAnswer, ConnectivityEvent, ConnectivityIntent};
use crate::discovery::{DiscoveryAnswer, DiscoveryEvent, DiscoveryIntent};
use crate::extensions::{ExtensionsAnswer, ExtensionsEvent, ExtensionsIntent};
use crate::family::{FamilyAnswer, FamilyEvent, FamilyIntent};
use crate::freshness::{FreshnessAnswer, FreshnessEvent, FreshnessIntent};
use crate::host::bridge::{HostAnswer, HostEvent, HostIntent};
use crate::library::{LibraryAnswer, LibraryEvent, LibraryIntent};
use crate::octave::{OctaveAnswer, OctaveEvent, OctaveIntent};
use crate::offline::{OfflineAnswer, OfflineEvent, OfflineIntent};
use crate::playback::{PlaybackAnswer, PlaybackEvent, PlaybackIntent};
use crate::probe::{ProbeAnswer, ProbeIntent};
use crate::session::discovery::{ConnectAnswer, ConnectIntent};
use crate::session::rapid::{RapidAnswer, RapidEvent, RapidIntent};
use crate::session::tv::{TvServerAnswer, TvServerIntent};
use crate::session::{SessionAnswer, SessionEvent, SessionIntent};
use crate::setup::{SetupAnswer, SetupIntent};
use crate::text::door::{TextAnswer, TextIntent};
use crate::watch_together::{WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent};

/// Ce que l'hôte dit au démarrage.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct StartConfig {
    /// Le fichier de la base locale ; absent : en mémoire.
    pub database_path: Option<String>,
    /// Le système de fichiers virtuel où ouvrir `database_path` (page web).
    pub database_vfs: Option<String>,
}

/// Une INTENTION : ce qu'un client demande au cœur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "domain", rename_all = "camelCase")]
#[ts(export)]
pub enum Intent {
    Capabilities(CapabilitiesIntent),
    Session(SessionIntent),
    Library(LibraryIntent),
    Playback(PlaybackIntent),
    #[cfg(not(feature = "without-offline"))]
    Offline(OfflineIntent),
    Accounts(AccountsIntent),
    Family(FamilyIntent),
    Discovery(DiscoveryIntent),
    WatchTogether(WatchTogetherIntent),
    Extensions(ExtensionsIntent),
    #[cfg(not(feature = "without-octave"))]
    Octave(OctaveIntent),
    Probe(ProbeIntent),
    /// La réponse de la plateforme à une demande du cœur (`host::bridge`).
    Host(HostIntent),
    /// Trouver un Jellyfin comme les clients officiels (`session::discovery`).
    Connect(ConnectIntent),
    /// La TV en mode serveur : jumelage par mot de passe (`session::tv`).
    TvServer(TvServerIntent),
    /// La connectivité de l'application : sondeur, cause, migration du serveur (`connectivity`).
    Connectivity(ConnectivityIntent),
    /// Ce qui n'existe qu'entre les comptes d'un serveur : notifications, tickets, partage, statistiques.
    Community(CommunityIntent),
    #[cfg(not(feature = "without-admin"))]
    /// L'administration du serveur : tableau de bord, mise à jour, accès à distance (`admin`).
    Admin(AdminIntent),
    #[cfg(not(feature = "without-admin"))]
    /// L'assistant d'installation côté client : parcours, aide, état (`setup`).
    Setup(SetupIntent),
    /// Les mises à jour du bureau : la règle, la vue, le plan du pilote (`app_update`).
    AppUpdate(AppUpdateIntent),
    /// La connexion rapide vers un serveur Tentacle : détection, code, validation (`session::rapid`).
    Rapid(RapidIntent),
    /// Les formats partagés : dates écrites, horloges d'un média, calendrier — par lot (`text`).
    Text(TextIntent),
    /// Les couleurs de l'app : la peau, les thèmes, ce qu'une image donne — en sRGB, prêtes (`appearance`).
    Appearance(AppearanceIntent),
    /// La fraîcheur des réponses : le tableau que chaque client applique à son cache (`freshness`).
    Freshness(FreshnessIntent),
}

/// Ce que le cœur répond à une intention acceptée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "domain", rename_all = "camelCase")]
#[ts(export)]
pub enum Answer {
    Capabilities(CapabilitiesAnswer),
    Session(SessionAnswer),
    Library(LibraryAnswer),
    Playback(PlaybackAnswer),
    #[cfg(not(feature = "without-offline"))]
    Offline(OfflineAnswer),
    Accounts(AccountsAnswer),
    Family(FamilyAnswer),
    Discovery(DiscoveryAnswer),
    WatchTogether(WatchTogetherAnswer),
    Extensions(ExtensionsAnswer),
    #[cfg(not(feature = "without-octave"))]
    Octave(OctaveAnswer),
    Probe(ProbeAnswer),
    Host(HostAnswer),
    Connect(ConnectAnswer),
    TvServer(TvServerAnswer),
    Connectivity(ConnectivityAnswer),
    Community(CommunityAnswer),
    #[cfg(not(feature = "without-admin"))]
    Admin(AdminAnswer),
    #[cfg(not(feature = "without-admin"))]
    Setup(SetupAnswer),
    AppUpdate(AppUpdateAnswer),
    Rapid(RapidAnswer),
    Text(TextAnswer),
    Appearance(AppearanceAnswer),
    Freshness(FreshnessAnswer),
}

/// La RÉPONSE à une intention. Un refus est une réponse comme une autre :
/// la porte ne lève jamais d'erreur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
#[ts(export)]
pub enum Reply {
    /// En boîte : une réponse de domaine peut être grande (une page de
    /// cartes), un refus ne l'est jamais — l'énumération reste petite.
    Ok(Box<Answer>),
    /// `code` vient d'une liste fermée ; jamais un message brut.
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
}

/// Le refus d'un domaine : un code d'une liste fermée, jamais un message brut
/// (il pourrait porter une adresse ou un jeton).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(pub &'static str);

/// Un ÉVÈNEMENT : ce que le cœur dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "domain", rename_all = "camelCase")]
#[ts(export)]
pub enum Event {
    Capabilities(CapabilitiesEvent),
    Session(SessionEvent),
    Library(LibraryEvent),
    Playback(PlaybackEvent),
    Offline(OfflineEvent),
    Accounts(AccountsEvent),
    Family(FamilyEvent),
    Discovery(DiscoveryEvent),
    WatchTogether(WatchTogetherEvent),
    Extensions(ExtensionsEvent),
    Octave(OctaveEvent),
    /// Une demande du cœur à la plateforme (`host::bridge`) — jamais montrée
    /// aux écouteurs de l'app.
    Host(HostEvent),
    Connectivity(ConnectivityEvent),
    AppUpdate(AppUpdateEvent),
    Rapid(RapidEvent),
    Freshness(FreshnessEvent),
    Community(CommunityEvent),
    Admin(AdminEvent),
}

impl Reply {
    pub fn refused(code: &'static str) -> Self {
        Self::Refused { code }
    }

    /// Le JSON qui traverse. Une réponse qui ne se sérialise pas (jamais vu)
    /// devient un refus, pas une panique.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| r#"{"status":"refused","code":"internal"}"#.to_owned())
    }
}
