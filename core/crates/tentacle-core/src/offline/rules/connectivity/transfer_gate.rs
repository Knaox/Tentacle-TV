//! LE PORTILLON des transferts sur un appareil qu'on emporte : ce que son réseau, l'app devant ou
//! derrière et les réglages permettent, et ce que le moteur en fait. Règle PURE.
//!
//! Elle vivait en TypeScript dans l'app mobile (`transferGate.ts`, `backgroundParallel.ts`,
//! `OfflineRuntimeSync.tsx`), rejouée à chaque rendu ; elle se décide ici, app endormie comprise.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::network_link::{OfflineNetworkFacts, OfflineNetworkType, network_of};

/// Le système de l'appareil : il ne traite pas une app derrière de la même façon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineSystem {
    /// L'app derrière est suspendue : seul ce qui est déjà remis au système avance.
    Ios,
    /// Le service de premier plan garde l'app vivante, moteur compris.
    Android,
}

/// Ce que la plateforme dit de l'appareil, à chaque changement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineDeviceReport {
    pub system: OfflineSystem,
    pub network: OfflineNetworkFacts,
    /// L'app est derrière (ou réveillée sans écran).
    pub behind: bool,
}

impl From<OfflineDeviceReport> for OfflineDeviceFacts {
    fn from(report: OfflineDeviceReport) -> Self {
        Self {
            system: report.system,
            network: network_of(&report.network),
            behind: report.behind,
        }
    }
}

/// Ce que le moteur en retient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfflineDeviceFacts {
    pub system: OfflineSystem,
    pub network: OfflineNetworkType,
    /// L'app est derrière (ou réveillée sans écran).
    pub behind: bool,
}

/// Les réglages de l'utilisateur, et ce que le moteur sait du serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateTerms {
    pub wifi_only: bool,
    /// « Continuer en arrière-plan ».
    pub background: bool,
    /// « Continuer en données mobiles », accepté jusqu'au prochain Wi-Fi.
    pub cellular_ack: bool,
    /// L'app est hors ligne, choisi ou subi.
    pub offline: bool,
    /// Le serveur, selon la dernière sonde ; `None` : aucune n'a répondu.
    pub reachable: Option<bool>,
}

/// Pourquoi rien ne part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineTransferWait {
    /// En données mobiles, « Wi-Fi seulement ».
    Wifi,
    /// Pas de réseau, ou pas de serveur.
    Network,
}

/// Le geste sur ce qui est déjà en route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateMove {
    /// Tout mettre de côté : pause SYSTÈME, jamais une pause de l'utilisateur.
    Suspend,
    /// Relever les pauses système.
    Resume,
    /// Le retour du serveur relèvera.
    Leave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferGate {
    pub can_transfer: bool,
    pub waits: Option<OfflineTransferWait>,
    pub gesture: GateMove,
    pub parallel: i64,
    pub music_parallel: i64,
    pub immediate_network_retries: i64,
    /// Ce qui part a-t-il le droit de passer par les données mobiles ? Dit à la tâche elle-même : sur l'iPhone, elle
    /// continue l'app endormie, quand plus personne ne peut la suspendre.
    pub cellular: bool,
}

/// Un film à la fois tant que l'app est là : deux se disputeraient la bande passante et le disque.
const PARALLEL: i64 = 1;
/// iPhone derrière : rien de neuf ne peut plus partir. On en remet trois au système AVANT la suspension,
/// il les mène au bout sans nous ; une saison n'avançait sinon que d'un épisode.
const PARALLEL_SUSPENDED: i64 = 3;
/// La musique : trois, partout. Leur temps part dans la préparation du serveur, qui se recouvre ; au-delà,
/// les demandes expireraient chez iOS avant que l'extension n'y vienne.
const MUSIC_PARALLEL: i64 = 3;
/// iPhone derrière : aucun minuteur n'y sonne. Une coupure repart aussitôt, la tâche remise au système
/// attend le réseau à notre place ; trois fois, puis le réveil du serveur ou le retour devant la relève.
const IMMEDIATE_RETRIES_SUSPENDED: i64 = 3;

fn waits_for_wifi(facts: &OfflineDeviceFacts, terms: &GateTerms) -> bool {
    terms.wifi_only && facts.network == OfflineNetworkType::Cellular && !terms.cellular_ack
}

pub fn transfer_gate(facts: &OfflineDeviceFacts, terms: &GateTerms) -> TransferGate {
    let wifi = waits_for_wifi(facts, terms);
    // Un réseau pas encore identifié ne LANCE rien sous « Wi-Fi seulement » ; il ne coupe pas ce qui tourne.
    let unidentified = terms.wifi_only && facts.network == OfflineNetworkType::Unknown;
    let kept_in_front = facts.behind && !terms.background;
    let suspended = facts.system == OfflineSystem::Ios && facts.behind;
    TransferGate {
        can_transfer: !wifi && !unidentified && !kept_in_front && !terms.offline,
        waits: if wifi {
            Some(OfflineTransferWait::Wifi)
        } else if terms.offline || facts.network == OfflineNetworkType::None {
            Some(OfflineTransferWait::Network)
        } else {
            None
        },
        gesture: if wifi || kept_in_front {
            GateMove::Suspend
        } else if terms.offline || terms.reachable == Some(false) {
            GateMove::Leave
        } else {
            GateMove::Resume
        },
        parallel: if suspended { PARALLEL_SUSPENDED } else { PARALLEL },
        music_parallel: MUSIC_PARALLEL,
        immediate_network_retries: if suspended { IMMEDIATE_RETRIES_SUSPENDED } else { 0 },
        cellular: !terms.wifi_only || terms.cellular_ack,
    }
}

#[cfg(test)]
#[path = "transfer_gate_tests.rs"]
mod tests;
