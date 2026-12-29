//! LE LIEN d'un appareil qu'on emporte : son réseau, dit par le natif, app endormie comprise (`offline/deviceFacts`).
//!
//! Un relais Wi-Fi ↔ cellulaire passe par un « aucun réseau » d'un instant : on attend avant de le croire. Au premier
//! mot de l'appareil, rien ne s'est relayé : un « aucun » est vrai tout de suite.

use super::monitor::{Monitor, device_online, say};
use crate::context::CoreContext;
use crate::host::TaskHandle;
use crate::offline::rules::connectivity::OfflineNetworkType;

const GRACE_MS: u64 = 1_500;

#[derive(Default)]
struct Link {
    lost: Option<TaskHandle>,
}

/// Le réseau a changé de nature. `before` : `None` au premier mot.
pub fn moved(context: &CoreContext, before: Option<OfflineNetworkType>, now: OfflineNetworkType) {
    // « Inconnu » ne dit rien : ni perte, ni retour. Une perte en attente le reste.
    if now == OfflineNetworkType::Unknown {
        return;
    }
    if let Some(pending) = context.with_state(|link: &mut Link| link.lost.take()) {
        pending.cancel();
    }
    context.with_state(|monitor: &mut Monitor| monitor.network = Some(now));
    match now {
        OfflineNetworkType::None if before.is_some_and(|before| before != OfflineNetworkType::Unknown) => {
            let task = context.clone();
            let handle = context.timers.after(GRACE_MS, move || {
                task.with_state(|link: &mut Link| link.lost = None);
                device_online(&task, false);
            });
            context.with_state(|link: &mut Link| link.lost = Some(handle));
        }
        OfflineNetworkType::None => device_online(context, false),
        // Au premier mot, la sonde du démarrage suffit ; ensuite, un réseau neuf se sonde aussitôt.
        _ if before.is_none() => {}
        _ => device_online(context, true),
    }
    say(context);
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use serde_json::json;

    use crate::connectivity::tests::{Health, ask, bench};
    use crate::host::testing::TestHost;
    use crate::offline::rules::connectivity::facts_named;

    fn tell(host: &TestHost, network: &str) {
        host.ask(json!({ "domain": "offline", "type": "deviceFacts",
            "facts": { "system": "ios", "network": facts_named(network), "behind": false } }));
    }

    fn state(host: &TestHost) -> (String, String) {
        let view = ask(host, "view", json!({}))["data"].clone();
        let text = |key: &str| view[key].as_str().unwrap_or("").to_owned();
        (text("state"), text("network"))
    }

    fn started() -> (TestHost, Rc<Cell<Health>>) {
        let (host, health) = bench();
        tell(&host, "wifi");
        ask(&host, "start", json!({}));
        host.advance(1_000);
        (host, health)
    }

    #[test]
    fn a_relay_between_two_networks_is_not_a_loss() {
        let (host, _) = started();
        tell(&host, "none");
        host.advance(1_000);
        tell(&host, "cellular");
        host.advance(5_000);
        assert_eq!(state(&host), ("online".to_owned(), "cellular".to_owned()));
    }

    /// Android dit parfois « aucun », puis « inconnu », le temps d'oublier le réseau perdu.
    #[test]
    fn an_unknown_network_does_not_hide_a_loss() {
        let (host, health) = started();
        health.set(Health::Down);
        tell(&host, "none");
        tell(&host, "unknown");
        host.advance(5_000);
        let view = ask(&host, "view", json!({}))["data"].clone();
        assert_eq!(
            (&view["state"], &view["network"]),
            (&json!("offline-auto"), &json!("none"))
        );
    }

    /// Le serveur répond de nouveau, son retour n'est pas confirmé : la page n'a pas à se vider entre les deux.
    #[test]
    fn the_cause_is_said_until_the_return_is_confirmed() {
        let (host, health) = started();
        health.set(Health::Down);
        host.advance(400_000);
        let said = || ask(&host, "view", json!({}))["data"].clone();
        let (state, copy) = (said()["state"].clone(), said()["copy"].clone());
        assert_eq!(state, "offline-auto");
        assert!(copy.is_object());
        health.set(Health::Fine);
        ask(&host, "probe", json!({}));
        let between = said();
        if between["state"] == "offline-auto" {
            assert_eq!((&between["reason"], &between["copy"]), (&json!(null), &copy));
        }
        host.advance(60_000);
        assert_eq!((&said()["state"], &said()["copy"]), (&json!("online"), &json!(null)));
    }

    #[test]
    fn a_link_that_stays_down_puts_the_app_offline_and_its_return_probes_at_once() {
        let (host, health) = started();
        health.set(Health::Down);
        tell(&host, "none");
        host.advance(5_000);
        assert_eq!(state(&host).0, "offline-auto");
        // Une bascule tient dix secondes au moins : au-delà, deux sondes suffisent au retour.
        host.advance(20_000);
        health.set(Health::Fine);
        tell(&host, "wifi");
        host.advance(5_000);
        assert_eq!(state(&host).0, "online");
    }
}
