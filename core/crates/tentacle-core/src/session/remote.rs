//! LA TÉLÉCOMMANDE DE L'APPAREIL — ce qu'un tableau de bord d'administration (« Sessions en direct »
//! de Tentacle, ou celui de Jellyfin) envoie à CET appareil : une commande de lecture (pause,
//! reprise, arrêt, saut…), une commande générale (piste audio, sous-titres) ou un message à
//! afficher. Avec un serveur Tentacle, il les relaie par le canal de session (`session:command`,
//! `session:general`, `session:message` — `sessionChannelMessages.ts`) ; en direct, Jellyfin les dit
//! sur la socket du compte (`Playstate`, `GeneralCommand`). Les deux chemins arrivent ici et en
//! sortent en un GESTE (`SessionEvent::Remote`) ou un MESSAGE (`admin_messages`, la pile montrée) : le
//! lecteur et la coquille de l'app appliquent, rien ne se décide chez eux. PUR, sauf `tell` et
//! `declare_capabilities` (en direct, l'appareil dit lui-même à Jellyfin qu'il se laisse piloter).
//!
//! Portage à l'identique de `useSessionRemote.ts` (`applySessionCommand`, `applySessionGeneral`), de
//! `generalMessage.ts` du serveur (le titre imposé par Jellyfin, les longueurs) et du délai de
//! `SessionMessageHost.tsx` (borné à 3–60 s ; sans délai, il reste jusqu'à ce qu'on le ferme).
//! Avant le 06/12 le bureau n'écoutait rien de tout cela : ni message, ni commande ne l'atteignait.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::SessionEvent;
use crate::context::CoreContext;
use crate::door::Event;
use crate::jellyfin::JellyfinRequest;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
const CAPABILITIES_PATH: &str = "/Sessions/Capabilities/Full";
/// Les pas de `Rewind` / `FastForward` — ceux des touches fléchées du lecteur web.
pub const REMOTE_REWIND_SECONDS: f64 = 10.0;
pub const REMOTE_FAST_FORWARD_SECONDS: f64 = 30.0;
/// Le titre que Jellyfin impose à un message envoyé SANS titre (10.11) : nos bandeaux disent déjà
/// « Message de l'administrateur », il s'affichait en doublon (`generalMessage.ts`).
const JELLYFIN_DEFAULT_HEADER: &str = "Message from Server";
const HEADER_MAX_CHARS: usize = 200;
const TEXT_MAX_CHARS: usize = 2_000;
/// Le délai que le serveur laisse passer (`generalMessage.ts`), puis celui que l'écran tient.
const SERVER_TIMEOUT_MAX_MS: f64 = 600_000.0;
pub const MESSAGE_MIN_MS: u32 = 3_000;
pub const MESSAGE_MAX_MS: u32 = 60_000;

/// Un geste du lecteur en cours, commandé de loin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "SessionRemoteGesture")]
pub enum RemoteGesture {
    /// Quitter le lecteur, comme son bouton retour.
    Stop,
    Pause,
    Play,
    /// `PlayPause` : l'inverse de l'état du lecteur.
    TogglePause,
    SeekTo {
        seconds: f64,
    },
    /// Retour ou avance rapide, à partir de la position du lecteur.
    SeekBy {
        seconds: f64,
    },
    Next,
    Previous,
    AudioTrack {
        index: i64,
    },
    /// `None` : sous-titres coupés (Jellyfin envoie -1).
    SubtitleTrack {
        index: Option<i64>,
    },
}

/// Un message de l'administrateur, à afficher par-dessus tout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SessionAdminMessage")]
pub struct AdminMessage {
    /// Le titre donné par l'administrateur ; vide : « Message de l'administrateur » seul.
    pub header: String,
    pub text: String,
    /// Combien de temps il reste à l'écran (3 à 60 s) ; `None` : jusqu'à ce qu'on le ferme.
    pub duration_ms: Option<u32>,
}

/// Ce qu'un tableau de bord demande à l'appareil.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoteNews {
    Gesture(RemoteGesture),
    Message(AdminMessage),
}

/// Une commande de lecture (`PlaystateCommand` de Jellyfin) : son geste ; `None` pour une inconnue.
pub fn playstate_gesture(command: &str, seek_position_ticks: Option<f64>) -> Option<RemoteGesture> {
    Some(match command {
        "Stop" => RemoteGesture::Stop,
        "Pause" => RemoteGesture::Pause,
        "Unpause" => RemoteGesture::Play,
        "PlayPause" => RemoteGesture::TogglePause,
        "NextTrack" => RemoteGesture::Next,
        "PreviousTrack" => RemoteGesture::Previous,
        "Seek" => RemoteGesture::SeekTo {
            seconds: seek_position_ticks.filter(|ticks| ticks.is_finite())? / TICKS_PER_SECOND,
        },
        "Rewind" => RemoteGesture::SeekBy {
            seconds: -REMOTE_REWIND_SECONDS,
        },
        "FastForward" => RemoteGesture::SeekBy {
            seconds: REMOTE_FAST_FORWARD_SECONDS,
        },
        _ => return None,
    })
}

/// `Number(value)` de JavaScript pour un argument de Jellyfin (une chaîne, parfois un nombre).
fn js_number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Number(number) => number.as_f64(),
        Value::String(text) if text.trim().is_empty() => Some(0.0),
        Value::String(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    }
}

/// Une commande générale : seuls les changements de piste concernent le lecteur.
pub fn general_gesture(name: &str, arguments: &Value) -> Option<RemoteGesture> {
    let index = js_number(arguments.get("Index")).filter(|index| index.is_finite() && index.fract() == 0.0)? as i64;
    match name {
        "SetAudioStreamIndex" => Some(RemoteGesture::AudioTrack { index }),
        "SetSubtitleStreamIndex" => Some(RemoteGesture::SubtitleTrack {
            index: (index >= 0).then_some(index),
        }),
        _ => None,
    }
}

fn clipped(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Le message à afficher (`DisplayMessage`) : le titre imposé par Jellyfin effacé, les longueurs et le
/// délai bornés (le serveur borne à 10 min, l'écran à 3–60 s).
pub fn admin_message(header: &str, text: &str, timeout_ms: Option<f64>) -> AdminMessage {
    let header = header.trim();
    let header = if header == JELLYFIN_DEFAULT_HEADER { "" } else { header };
    let duration_ms = timeout_ms
        .filter(|timeout| timeout.is_finite() && *timeout > 0.0)
        .map(|timeout| {
            timeout
                .min(SERVER_TIMEOUT_MAX_MS)
                .clamp(f64::from(MESSAGE_MIN_MS), f64::from(MESSAGE_MAX_MS)) as u32
        });
    AdminMessage {
        header: clipped(header, HEADER_MAX_CHARS),
        text: clipped(text, TEXT_MAX_CHARS),
        duration_ms,
    }
}

fn general_news(name: &str, arguments: &Value) -> Option<RemoteNews> {
    if name == "DisplayMessage" {
        let text = |key: &str| arguments.get(key).and_then(Value::as_str).unwrap_or("");
        let message = admin_message(text("Header"), text("Text"), js_number(arguments.get("TimeoutMs")));
        return Some(RemoteNews::Message(message));
    }
    general_gesture(name, arguments).map(RemoteNews::Gesture)
}

/// Un message du canal de session du serveur Tentacle : ce qu'il demande à l'appareil, s'il en est un.
pub fn from_channel(message: &Value) -> Option<RemoteNews> {
    let text = |key: &str| message.get(key).and_then(Value::as_str);
    match text("type")? {
        "session:command" => {
            let ticks = message.get("seekPositionTicks").and_then(Value::as_f64);
            playstate_gesture(text("command")?, ticks).map(RemoteNews::Gesture)
        }
        "session:general" => general_news(text("name")?, message.get("arguments").unwrap_or(&Value::Null)),
        // Le serveur a déjà effacé le titre de Jellyfin et borné le texte ; l'écran borne le délai.
        "session:message" => Some(RemoteNews::Message(admin_message(
            text("header").unwrap_or(""),
            text("text").unwrap_or(""),
            message.get("timeoutMs").and_then(Value::as_f64),
        ))),
        _ => None,
    }
}

/// Un message de la socket de Jellyfin (connexion directe) : ce qu'il demande à l'appareil.
pub fn from_jellyfin(message: &Value) -> Option<RemoteNews> {
    let data = message.get("Data")?;
    match message.get("MessageType").and_then(Value::as_str)? {
        "Playstate" => {
            let ticks = data.get("SeekPositionTicks").and_then(Value::as_f64);
            let command = data.get("Command").and_then(Value::as_str)?;
            playstate_gesture(command, ticks).map(RemoteNews::Gesture)
        }
        "GeneralCommand" => general_news(
            data.get("Name").and_then(Value::as_str)?,
            data.get("Arguments").unwrap_or(&Value::Null),
        ),
        _ => None,
    }
}

/// Dit aux clients ce qu'un tableau de bord demande.
pub fn tell(context: &CoreContext, news: Option<RemoteNews>) {
    match news {
        Some(RemoteNews::Gesture(gesture)) => context.events.emit(&Event::Session(SessionEvent::Remote { gesture })),
        Some(RemoteNews::Message(message)) => super::admin_messages::push(context, message),
        None => {}
    }
}

/// Ce que l'appareil sait faire, dit à Jellyfin EN DIRECT — le corps que le serveur Tentacle pose pour
/// l'appareil quand il y en a un (`DEVICE_CAPABILITIES`, `jellyfinCalls.ts`). Sans `SupportsMediaControl`,
/// aucun tableau de bord ne propose de télécommande, socket ouverte ou non (`SupportsRemoteControl`,
/// 10.11) : relevé du 06/12, la session du bureau en direct disait `SupportsRemoteControl: false`.
pub fn device_capabilities() -> Value {
    json!({
        "PlayableMediaTypes": ["Video", "Audio"],
        "SupportedCommands": ["DisplayMessage", "SetAudioStreamIndex", "SetSubtitleStreamIndex"],
        "SupportsMediaControl": true,
        "SupportsPersistentIdentifier": true,
    })
}

/// À chaque ouverture de la socket du compte en direct (`library/live/runtime.rs`) : les capacités de
/// l'appareil, dites à Jellyfin (un échec se retentera à la prochaine ouverture).
pub fn declare_capabilities(context: &CoreContext) {
    let Ok(jellyfin) = context.jellyfin() else {
        return;
    };
    context.tasks.spawn(async move {
        let request = JellyfinRequest::post(CAPABILITIES_PATH).json(&device_capabilities());
        let _ = jellyfin.execute(request).await;
    });
}

#[cfg(test)]
#[path = "remote_tests.rs"]
mod tests;
