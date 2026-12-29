//! Les essais du portillon des transferts (`transfer_gate.rs`).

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
