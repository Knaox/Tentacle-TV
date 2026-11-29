//! Les sondes de ce que l'HÔTE prête : la minuterie, les sockets, les
//! services de sa plateforme. Elles ne prouvent rien du cœur — elles disent
//! si l'habit d'une plateforme tient (natif, page, Node).

use std::cell::Cell;
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::{DeviceInfo, SocketEvent, SocketMessage, SocketRequest, TextCollation};

/// Le résultat de l'essai de la minuterie.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimerProbe {
    /// Le temps réellement attendu, à l'horloge monotone de l'hôte.
    pub waited_ms: u32,
    /// Le nombre de tours de la répétition pendant l'attente.
    pub ticks: u32,
}

/// Attend `delay_ms`, une répétition au quart du délai tournant à côté.
pub async fn probe_timer(context: &CoreContext, delay_ms: u32) -> TimerProbe {
    let started = context.host.clock.monotonic_ms();
    let ticks = Rc::new(Cell::new(0_u32));
    let counter = ticks.clone();
    let repeating = context
        .timers
        .every(u64::from(delay_ms / 4).max(1), move || counter.set(counter.get() + 1));
    context.timers.wait(u64::from(delay_ms)).await;
    repeating.cancel();
    TimerProbe {
        waited_ms: (context.host.clock.monotonic_ms() - started) as u32,
        ticks: ticks.get(),
    }
}

/// Le résultat de l'essai d'une socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SocketProbe {
    /// Le premier texte reçu après l'envoi ; `null` si rien n'est revenu.
    pub echoed: Option<String>,
    /// Vrai si cet hôte pose des en-têtes sur la poignée de main.
    pub sends_headers: bool,
    /// Vrai si la socket a fini fermée après notre demande.
    pub closed: bool,
}

/// Le temps laissé à chaque étape de l'essai d'une socket.
const SOCKET_STEP_MS: u64 = 5_000;

/// Ouvre une socket, envoie `text`, attend ce qui revient, ferme.
pub async fn probe_socket(context: &CoreContext, url: String, text: String) -> Result<SocketProbe, Refusal> {
    let sockets = &context.host.sockets;
    let request = SocketRequest::new(url).timeout(SOCKET_STEP_MS as u32);
    let socket = sockets.connect(request).await.map_err(|error| Refusal(error.code()))?;
    socket
        .send(SocketMessage::Text(text))
        .map_err(|error| Refusal(error.code()))?;
    let echoed = match context.timers.timeout(SOCKET_STEP_MS, socket.receive()).await {
        Ok(SocketEvent::Message(message)) => message.as_text().map(str::to_owned),
        _ => None,
    };
    socket.close(1000);
    let closed = context
        .timers
        .timeout(SOCKET_STEP_MS, async {
            while !matches!(socket.receive().await, SocketEvent::Closed(_)) {}
        })
        .await
        .is_ok();
    Ok(SocketProbe {
        echoed,
        sends_headers: sockets.sends_headers(),
        closed,
    })
}

/// Le résultat de l'essai des services de la plateforme.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlatformProbe {
    /// La valeur relue dans le stockage de l'app après écriture.
    pub value: Option<String>,
    /// L'identité de l'appareil ; `null` si la plateforme ne la donne pas.
    pub device: Option<DeviceInfo>,
    /// « ok » si le coffre a gardé puis rendu une valeur, sinon le code du refus.
    pub vault: String,
    /// Un identifiant tiré du hasard de l'hôte.
    pub uuid: String,
    /// Trois titres classés par l'hôte (sans égard aux accents ni à la casse,
    /// chiffres en nombres) ; `null` s'il ne sait pas trier du texte.
    pub sorted: Option<Vec<String>>,
}

/// Écrit puis relit une clé du stockage de l'app, éprouve le coffre, lit
/// l'identité de l'appareil, tire un identifiant.
pub async fn probe_platform(context: &CoreContext, key: String, value: String) -> Result<PlatformProbe, Refusal> {
    let services = &context.services;
    services
        .store
        .set(&key, &value)
        .await
        .map_err(|error| Refusal(error.code()))?;
    let read = services.store.get(&key).await.map_err(|error| Refusal(error.code()))?;
    services
        .store
        .remove(&key)
        .await
        .map_err(|error| Refusal(error.code()))?;
    let vault = match services.vault.set(&key, &value).await {
        Ok(()) => match services.vault.get(&key).await {
            Ok(kept) if kept.as_deref() == Some(value.as_str()) => {
                let _ = services.vault.remove(&key).await;
                "ok"
            }
            Ok(_) => "vault_mismatch",
            Err(error) => error.code(),
        },
        Err(error) => error.code(),
    };
    let titles = ["Épisode 10", "épisode 2", "Avatar"].map(str::to_owned).to_vec();
    let collation = TextCollation::default().base().numeric();
    Ok(PlatformProbe {
        value: read,
        device: services.device().await.ok(),
        vault: vault.to_owned(),
        uuid: context.random.uuid_v4(),
        sorted: services
            .sort_by_text(titles, |title| title.clone(), &collation)
            .await
            .ok(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::host::SocketError;
    use crate::host::testing::TestHost;

    #[test]
    fn the_timer_probe_waits_and_ticks_on_the_host_clock() {
        let host = TestHost::new();
        let reply = host.ask(json!({ "domain": "probe", "type": "timer", "delayMs": 400 }));
        // À l'échéance commune (400 ms), l'attente lancée la première l'emporte sur le 4e tour.
        assert_eq!(reply["data"], json!({ "waitedMs": 400, "ticks": 3 }));
        assert_eq!(
            host.alive_tasks(),
            0,
            "la répétition annulée ne laisse rien derrière elle"
        );
    }

    #[test]
    fn the_socket_probe_sends_reads_the_echo_and_closes() {
        let host = TestHost::new();
        host.sockets.serve(|text| vec![format!("écho : {text}")]);
        let reply =
            host.ask(json!({ "domain": "probe", "type": "socket", "url": "ws://banc.test/echo", "text": "coucou" }));
        assert_eq!(
            reply["data"],
            json!({ "echoed": "écho : coucou", "sendsHeaders": true, "closed": true })
        );
        assert_eq!(host.elapsed_ms(), 0, "rien n'a attendu");
    }

    #[test]
    fn a_socket_that_does_not_open_is_a_named_refusal() {
        let host = TestHost::new();
        host.sockets.refuse_next(SocketError::Refused(401));
        let reply = host.ask(json!({ "domain": "probe", "type": "socket", "url": "ws://banc.test", "text": "x" }));
        assert_eq!(reply, json!({ "status": "refused", "code": "socket_unauthorized" }));
    }

    #[test]
    fn the_platform_probe_goes_through_storage_vault_and_device() {
        let host = TestHost::new();
        let reply = host.ask(json!({ "domain": "probe", "type": "platform", "key": "tentacle_probe", "value": "42" }));
        assert_eq!(reply["data"]["value"], "42");
        assert_eq!(reply["data"]["vault"], "ok");
        assert_eq!(reply["data"]["device"]["clientName"], "Tentacle TV - Mobile");
        assert_eq!(reply["data"]["uuid"].as_str().map(str::len), Some(36));
        assert_eq!(reply["data"]["sorted"], json!(["Avatar", "épisode 2", "Épisode 10"]));
        assert_eq!(host.platform.item("tentacle_probe"), None, "la sonde ne laisse rien");

        host.platform.without_vault();
        let reply = host.ask(json!({ "domain": "probe", "type": "platform", "key": "k", "value": "v" }));
        assert_eq!(reply["data"]["vault"], "host_unsupported");
    }

    #[test]
    fn a_silent_socket_gives_up_after_its_delay() {
        let host = TestHost::new();
        let reply = host.ask(json!({ "domain": "probe", "type": "socket", "url": "ws://banc.test", "text": "x" }));
        assert_eq!(reply["data"]["echoed"], json!(null));
        assert_eq!(host.elapsed_ms(), 5_000);
    }
}
