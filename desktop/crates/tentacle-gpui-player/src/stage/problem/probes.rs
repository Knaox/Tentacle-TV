//! Les SONDES d'un échec de lecture (`probeReachability`, `probeStream` de `problems/diagnose.ts`) :
//! qui ne répond pas, et un octet du flux et du fichier source. Elles ne partent qu'à l'échec, jamais
//! en lecture normale. La part pure (quand sonder, suivre une liste HLS, ce que les réponses
//! ajoutent) est au moteur (`playback::problems`) ; ici, les requêtes.
//! ⚠️ Les adresses portent le jeton : jamais journalisées.

use std::time::Duration;

use serde_json::Value;
use tentacle_client::{
    Client, ConnectivityAnswer, ConnectivityIntent, OfflineReason, PlaybackAddressAnswer, PlaybackAddressIntent,
    PlaybackAnswer, PlaybackIntent,
};
use tentacle_core::playback::device::PlaybackRefusal;
use tentacle_core::playback::problems::{
    Reachability, STREAM_PROBE_DEPTH, STREAM_PROBE_TIMEOUT_MS, StreamProbe, first_playlist_entry, is_playlist,
};
use tentacle_core::playback::recovery::PlaybackFailureKind;
use tentacle_core::playback::url::StreamUrlOptions;

const USER_AGENT: &str = "Tentacle TV - Desktop";

/// `probeReachability` : une sonde complète des serveurs, menée par le moteur. Comme CEF : joignable
/// → `ok` ; Jellyfin seul muet → `jellyfin` ; tout le reste accuse le serveur Tentacle.
pub(super) async fn probe_servers(client: &Client) -> Option<Reachability> {
    match client.ask(ConnectivityIntent::Probe).await {
        Ok(ConnectivityAnswer::Probe(view)) => Some(match (view.reachable, view.reason) {
            (Some(false), Some(OfflineReason::Jellyfin)) => Reachability::Jellyfin,
            (Some(false), _) => Reachability::Backend,
            _ => Reachability::Ok,
        }),
        _ => None,
    }
}

/// L'adresse du FICHIER source (`directPlayUrl` : le fichier tel quel), bâtie par le moteur.
pub(super) async fn source_url(client: &Client, item_id: &str, media_source_id: &str) -> Option<String> {
    let options = StreamUrlOptions {
        media_source_id: Some(media_source_id.to_owned()),
        direct_play: Some(true),
        ..StreamUrlOptions::default()
    };
    let intent = PlaybackIntent::Address(Box::new(PlaybackAddressIntent::StreamAddress {
        item_id: item_id.to_owned(),
        options: Some(Box::new(options)),
    }));
    match client.ask(intent).await.ok()? {
        PlaybackAnswer::Address(answer) => match *answer {
            PlaybackAddressAnswer::StreamAddress(url) => Some(url),
            _ => None,
        },
        _ => None,
    }
}

fn answered() -> StreamProbe {
    StreamProbe {
        answered: Some(true),
        ..StreamProbe::default()
    }
}

/// Le corps d'un 403 dit-il que ce sont les droits de lecture du compte (`{ code }`) ?
fn refusal_of(body: &[u8]) -> Option<PlaybackRefusal> {
    let code = serde_json::from_slice::<Value>(body).ok()?;
    match code.get("code")?.as_str()? {
        "playback_not_allowed" => Some(PlaybackRefusal::PlaybackNotAllowed),
        "conversion_not_allowed" => Some(PlaybackRefusal::ConversionNotAllowed),
        _ => None,
    }
}

/// `probeStream`, sur l'environnement tokio du moteur (reqwest y vit).
async fn probe(url: String) -> StreamProbe {
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_millis(STREAM_PROBE_TIMEOUT_MS))
        .user_agent(USER_AGENT)
        .build()
    else {
        return StreamProbe::default();
    };
    let mut target = url;
    for depth in 0..STREAM_PROBE_DEPTH {
        let response = match client.get(&target).header("Range", "bytes=0-0").send().await {
            Ok(response) => response,
            // Une liste a répondu avant : le flux existe, c'est sa suite qui ne vient pas.
            Err(_) if depth > 0 => return answered(),
            Err(error) => {
                let kind = if error.is_timeout() {
                    PlaybackFailureKind::Timeout
                } else {
                    PlaybackFailureKind::Network
                };
                return StreamProbe {
                    kind: Some(kind),
                    ..StreamProbe::default()
                };
            }
        };
        let status = response.status();
        if !status.is_success() {
            let refusal = if status.as_u16() == 403 {
                response.bytes().await.ok().and_then(|body| refusal_of(&body))
            } else {
                None
            };
            return StreamProbe {
                status: Some(f64::from(status.as_u16())),
                refusal,
                ..StreamProbe::default()
            };
        }
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        if !is_playlist(&target, content_type.as_deref()) {
            return answered();
        }
        let Ok(body) = response.bytes().await else {
            return answered();
        };
        match first_playlist_entry(&String::from_utf8_lossy(&body), &target) {
            Some(next) => target = next,
            None => return answered(),
        }
    }
    answered()
}

/// Une sonde lancée (un octet du flux ou du fichier source) : elle court sur l'environnement tokio
/// du moteur dès sa naissance, pendant que l'on sonde les serveurs (`Promise.all`).
pub(super) struct Probe(Option<tokio::task::JoinHandle<StreamProbe>>);

/// Lance la sonde de cette adresse. Hors de l'app (un essai sans moteur), elle ne saura rien.
pub(super) fn start(url: String) -> Probe {
    Probe(tentacle_gpui_kit::runtime::handle().map(|handle| handle.spawn(probe(url))))
}

/// La réponse d'une sonde lancée ; `None` : pas de sonde.
pub(super) async fn finish(probe: Option<Probe>) -> Option<StreamProbe> {
    match probe?.0 {
        Some(task) => Some(task.await.unwrap_or_default()),
        None => Some(StreamProbe::default()),
    }
}
