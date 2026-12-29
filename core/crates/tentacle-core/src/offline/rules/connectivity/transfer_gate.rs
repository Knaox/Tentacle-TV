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
mod tests {
    use super::super::network_link::facts_named;
    use super::*;

    const FACTS: OfflineDeviceFacts = OfflineDeviceFacts {
        system: OfflineSystem::Ios,
        network: OfflineNetworkType::Wifi,
        behind: false,
    };
    const TERMS: GateTerms = GateTerms {
        wifi_only: true,
        background: true,
        cellular_ack: false,
        offline: false,
        reachable: Some(true),
    };

    #[test]
    fn mobile_data_waits_for_the_wifi_unless_accepted() {
        let cellular = OfflineDeviceFacts {
            network: OfflineNetworkType::Cellular,
            ..FACTS
        };
        let gate = transfer_gate(&cellular, &TERMS);
        assert_eq!(
            (gate.can_transfer, gate.waits, gate.gesture),
            (false, Some(OfflineTransferWait::Wifi), GateMove::Suspend)
        );
        for terms in [
            GateTerms {
                cellular_ack: true,
                ..TERMS
            },
            GateTerms {
                wifi_only: false,
                ..TERMS
            },
        ] {
            let gate = transfer_gate(&cellular, &terms);
            assert_eq!(
                (gate.can_transfer, gate.waits, gate.gesture),
                (true, None, GateMove::Resume)
            );
        }
    }

    #[test]
    fn a_network_is_named_from_its_facts() {
        for (name, kind) in [
            ("wifi", OfflineNetworkType::Wifi),
            ("cellular", OfflineNetworkType::Cellular),
            ("none", OfflineNetworkType::None),
            ("other", OfflineNetworkType::Other),
            ("unknown", OfflineNetworkType::Unknown),
        ] {
            assert_eq!(network_of(&facts_named(name)), kind);
        }
        // Un réseau privé par-dessus le Wi-Fi reste du Wi-Fi ; un câble en vaut un.
        let wired = OfflineNetworkFacts {
            wired: true,
            ..facts_named("cellular")
        };
        assert_eq!(network_of(&wired), OfflineNetworkType::Wifi);
    }

    /// En plein Wi-Fi aussi, la tâche part avec sa règle : c'est le réseau d'après qui compte.
    #[test]
    fn what_starts_on_the_wifi_already_carries_the_rule() {
        assert!(!transfer_gate(&FACTS, &TERMS).cellular);
        for terms in [
            GateTerms {
                wifi_only: false,
                ..TERMS
            },
            GateTerms {
                cellular_ack: true,
                ..TERMS
            },
        ] {
            assert!(transfer_gate(&FACTS, &terms).cellular);
        }
    }

    #[test]
    fn an_unidentified_network_starts_nothing_and_cuts_nothing() {
        let unknown = OfflineDeviceFacts {
            network: OfflineNetworkType::Unknown,
            ..FACTS
        };
        let gate = transfer_gate(&unknown, &TERMS);
        assert_eq!(
            (gate.can_transfer, gate.waits, gate.gesture),
            (false, None, GateMove::Resume)
        );
        assert!(
            transfer_gate(
                &unknown,
                &GateTerms {
                    wifi_only: false,
                    ..TERMS
                }
            )
            .can_transfer
        );
    }

    /// Wi-Fi reconnu avant la première sonde : ce qui attendait repart (recette Android D3).
    #[test]
    fn the_wifi_resumes_before_the_server_has_been_probed_but_not_when_it_is_known_to_be_down() {
        assert_eq!(
            transfer_gate(
                &FACTS,
                &GateTerms {
                    reachable: None,
                    ..TERMS
                }
            )
            .gesture,
            GateMove::Resume
        );
        assert_eq!(
            transfer_gate(
                &FACTS,
                &GateTerms {
                    reachable: Some(false),
                    ..TERMS
                }
            )
            .gesture,
            GateMove::Leave
        );
        let offline = transfer_gate(&FACTS, &GateTerms { offline: true, ..TERMS });
        assert_eq!(
            (offline.can_transfer, offline.waits, offline.gesture),
            (false, Some(OfflineTransferWait::Network), GateMove::Leave)
        );
    }

    #[test]
    fn behind_ios_hands_several_transfers_over_and_android_keeps_its_pace() {
        let ios = transfer_gate(&OfflineDeviceFacts { behind: true, ..FACTS }, &TERMS);
        assert_eq!(
            (ios.parallel, ios.immediate_network_retries, ios.can_transfer),
            (3, 3, true)
        );
        let android = OfflineDeviceFacts {
            system: OfflineSystem::Android,
            behind: true,
            ..FACTS
        };
        let gate = transfer_gate(&android, &TERMS);
        assert_eq!(
            (gate.parallel, gate.immediate_network_retries, gate.can_transfer),
            (1, 0, true)
        );
    }

    #[test]
    fn without_background_transfers_everything_stops_behind_and_comes_back_in_front() {
        let terms = GateTerms {
            background: false,
            ..TERMS
        };
        let behind = transfer_gate(&OfflineDeviceFacts { behind: true, ..FACTS }, &terms);
        assert_eq!((behind.can_transfer, behind.gesture), (false, GateMove::Suspend));
        assert_eq!(transfer_gate(&FACTS, &terms).gesture, GateMove::Resume);
    }
}
