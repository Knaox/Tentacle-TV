//! LE CANAL DU SERVEUR TENTACLE (`/api/ws`), tenu par le cœur en mode serveur.
//! C'est par lui que le serveur dit les rangées à rafraîchir (`home:update`)
//! et la santé de Jellyfin (`server:jellyfin`) : le cœur en tire les MÊMES
//! évènements qu'en direct (`library/homeUpdate`, `library/jellyfinHealth`),
//! les clients n'écoutent qu'une chose dans les deux modes.
//!
//! La tenue est celle de `packages/api-client/src/socket/tentacleSocket.ts` et
//! de `sessionChannel.ts` : le jeton part dans le PREMIER message (`auth`),
//! jamais dans l'adresse ; `auth_ok` ouvre le canal, qui s'annonce alors
//! (`session:hello`) ; un `ping` toutes les 30 s ; rouvert après 1 s, 2 s…
//! 30 s au plus ; un refus du jeton l'arrête pour de bon.
//!
//! La socket est PARTAGÉE : un autre domaine (Watch Together, le suivi de
//! lecture) s'y abonne (`subscribe`) et y écrit (`send`) sans en ouvrir une.
//! Ce qui vit encore hors du moteur la lit aussi, par la porte
//! (`channel_door.rs`) : UN appareil, UN canal, une séance au tableau de bord.

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::channel_door;
use super::relay::carousel_query_keys;
use super::runtime::receive_server_health;
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::sync::{Either, race};
use crate::host::{Socket, SocketEvent, SocketMessage, SocketRequest, socket_url};
use crate::library::LibraryEvent;
use crate::library::health::outage::JellyfinHealthState;
use crate::library::remote::cards::forget_lists;

const INITIAL_BACKOFF_MS: u64 = 1_000;
const MAX_BACKOFF_MS: u64 = 30_000;
const PING_INTERVAL_MS: u64 = 30_000;
/// La version du canal de session annoncée dans `session:hello`.
const SESSION_CHANNEL_VERSION: u32 = 1;
/// Un canal ouvert parle au moins à chaque battement. Plus muet que ça : l'app a dormi, et le serveur, sans réponse, a fermé.
const ASLEEP_MS: i64 = PING_INTERVAL_MS as i64 + 10_000;
/// Ce qu'une notification fraîche périme : la cloche, les tickets, la fiche d'un ticket
/// (`NOTIFICATION_LIVE_KEYS`, `packages/api-client/src/hooks/useNotificationsLive.ts`).
const NOTIFICATION_LIVE_KEYS: [&str; 3] = ["notifications", "tickets", "ticket"];

/// Où en est le canal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ServerChannelStatus")]
pub enum ChannelStatus {
    #[default]
    Idle,
    Connecting,
    /// Authentifié : le serveur parle.
    Open,
    Closed,
    /// Le serveur a refusé le jeton : on ne réessaie pas.
    AuthError,
}

type Listener = Rc<dyn Fn(&Value)>;

#[derive(Default)]
pub struct ServerChannelState {
    generation: u64,
    running: bool,
    pub status: ChannelStatus,
    socket: Option<Rc<dyn Socket>>,
    /// Le dernier signe du serveur.
    heard_at: i64,
    listeners: Vec<Listener>,
}

fn is_current(context: &CoreContext, generation: u64) -> bool {
    context.read_state(|channel: &ServerChannelState| channel.running && channel.generation == generation)
}

fn set_status(context: &CoreContext, status: ChannelStatus) {
    let moved =
        context.with_state(|channel: &mut ServerChannelState| std::mem::replace(&mut channel.status, status) != status);
    if moved {
        channel_door::tell_status(context, status);
    }
}

pub fn is_running(context: &CoreContext) -> bool {
    context.read_state(|channel: &ServerChannelState| channel.running)
}

/// S'abonne à TOUS les messages du serveur (un autre domaine y lit les siens).
pub fn subscribe(context: &CoreContext, listener: impl Fn(&Value) + 'static) {
    context.with_state(|channel: &mut ServerChannelState| channel.listeners.push(Rc::new(listener)));
}

/// Écrit au serveur ; `false` si le canal n'est pas ouvert.
pub fn send(context: &CoreContext, message: &Value) -> bool {
    let socket = context.read_state(|channel: &ServerChannelState| {
        (channel.status == ChannelStatus::Open)
            .then(|| channel.socket.clone())
            .flatten()
    });
    socket.is_some_and(|socket| socket.send(SocketMessage::Text(message.to_string())).is_ok())
}

/// Démarre le canal ; sans effet s'il tourne. Rend `false` sans serveur Tentacle.
pub fn start(context: &CoreContext) -> bool {
    if context.tentacle().is_err() {
        return false;
    }
    let generation = context.with_state(|channel: &mut ServerChannelState| {
        if channel.running {
            return None;
        }
        channel.generation += 1;
        channel.running = true;
        Some(channel.generation)
    });
    if let Some(generation) = generation {
        let task = context.clone();
        context.tasks.spawn(async move { watch(task, generation).await });
    }
    true
}

pub fn stop(context: &CoreContext) {
    let socket = context.with_state(|channel: &mut ServerChannelState| {
        channel.generation += 1;
        channel.running = false;
        channel.socket.take()
    });
    set_status(context, ChannelStatus::Idle);
    if let Some(socket) = socket {
        socket.close(1000);
    }
}

/// Le serveur est revenu : la reconnexion part tout de suite, sans attendre un recul monté jusqu'à 30 s.
pub fn retry(context: &CoreContext) {
    if context.read_state(|channel: &ServerChannelState| channel.running && channel.status == ChannelStatus::Closed) {
        stop(context);
        start(context);
    }
}

/// L'app revient : endormie avec elle, la connexion peut être morte sans l'avoir dit. Elle se rouvre alors tout de suite ; vive,
/// elle reste.
pub fn wake(context: &CoreContext) {
    let now = context.now_ms();
    if context.read_state(|channel: &ServerChannelState| {
        channel.running && channel.status == ChannelStatus::Open && now - channel.heard_at > ASLEEP_MS
    }) {
        stop(context);
        start(context);
    } else {
        retry(context);
    }
}

async fn watch(context: CoreContext, generation: u64) {
    let mut backoff = INITIAL_BACKOFF_MS;
    while is_current(&context, generation) {
        let Ok(server) = context.tentacle() else { break };
        let access = server.access().clone();
        let Some(base) = socket_url(crate::net::normalize_base_url(&access.server_url)) else {
            break;
        };
        set_status(&context, ChannelStatus::Connecting);
        if let Ok(socket) = context
            .host
            .sockets
            .connect(SocketRequest::new(format!("{base}/api/ws")))
            .await
        {
            backoff = INITIAL_BACKOFF_MS;
            context.with_state(|channel: &mut ServerChannelState| channel.socket = Some(socket.clone()));
            // Le jeton part dans le premier message, jamais dans l'adresse.
            if let Some(token) = access.token.as_deref() {
                let _ = socket.send(SocketMessage::Text(
                    json!({ "type": "auth", "token": token }).to_string(),
                ));
            }
            let refused = serve(&context, &socket).await;
            context.with_state(|channel: &mut ServerChannelState| channel.socket = None);
            if refused {
                context.with_state(|channel: &mut ServerChannelState| channel.running = false);
                set_status(&context, ChannelStatus::AuthError);
                return;
            }
        }
        if !is_current(&context, generation) {
            break;
        }
        set_status(&context, ChannelStatus::Closed);
        context.timers.wait(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF_MS);
    }
}

/// Sert le canal ouvert jusqu'à sa fin ; `true` : le serveur a refusé le jeton.
async fn serve(context: &CoreContext, socket: &Rc<dyn Socket>) -> bool {
    let clock = &context.host.clock;
    let mut next_ping = clock.monotonic_ms() + PING_INTERVAL_MS;
    loop {
        let wait = next_ping.saturating_sub(clock.monotonic_ms());
        match race(socket.receive(), context.timers.wait(wait)).await {
            Either::First(SocketEvent::Closed(_)) => return false,
            Either::First(SocketEvent::Message(message)) => {
                let now = context.now_ms();
                context.with_state(|channel: &mut ServerChannelState| channel.heard_at = now);
                let Some(message) = message
                    .as_text()
                    .and_then(|text| serde_json::from_str::<Value>(text).ok())
                else {
                    continue;
                };
                if on_message(context, socket, &message) {
                    socket.close(1000);
                    return true;
                }
            }
            Either::Second(()) => {
                let ping = json!({ "type": "ping", "t": context.now_ms() });
                let _ = socket.send(SocketMessage::Text(ping.to_string()));
                next_ping = clock.monotonic_ms() + PING_INTERVAL_MS;
            }
        }
    }
}

/// Un message du serveur ; `true` : le jeton est refusé pour de bon.
fn on_message(context: &CoreContext, socket: &Rc<dyn Socket>, message: &Value) -> bool {
    let text = |name: &str| message.get(name).and_then(Value::as_str);
    match text("type") {
        Some("auth_ok") => {
            set_status(context, ChannelStatus::Open);
            let _ = socket.send(SocketMessage::Text(session_hello(context).to_string()));
        }
        Some("auth_error") => {
            // Le serveur n'a pas pu vérifier (Jellyfin muet) : on réessaiera.
            if !matches!(text("reason"), Some("server_unreachable" | "timeout")) {
                // La raison du refus (compte désactivé, hors plage, appareil retiré) : l'app en fait sa page.
                channel_door::tell_message(context, message);
                return true;
            }
        }
        Some("home:update") => {
            if let Some(carousel) = text("carousel") {
                // Les listes de séries gardées pour les cartes ne valent plus.
                if matches!(carousel, "watchlist" | "favorites") {
                    forget_lists(context);
                }
                // Un ajout : la liste des bibliothèques et leurs comptes se reliront (`useHomeWebSocket`).
                if carousel == "recently_added" {
                    crate::library::remote::libraries_memo::forget(context);
                }
                context.events.emit(&Event::Library(LibraryEvent::HomeUpdate {
                    user_id: context.session.user_id(),
                    query_keys: carousel_query_keys(carousel),
                    carousels: vec![carousel.to_owned()],
                }));
            }
        }
        // Une notification vient d'être écrite pour ce compte (un ticket a bougé, une invitation…) :
        // la cloche et les tickets relisent (`NOTIFICATION_LIVE_KEYS` de `useNotificationsLive`).
        Some("notifications:update") => {
            context.events.emit(&Event::Library(LibraryEvent::HomeUpdate {
                user_id: context.session.user_id(),
                query_keys: NOTIFICATION_LIVE_KEYS
                    .iter()
                    .map(|key| vec![(*key).to_owned()])
                    .collect(),
                carousels: vec!["notifications".to_owned()],
            }));
        }
        // Un tableau de bord commande cet appareil, ou lui écrit (`session/remote.rs`).
        Some("session:command" | "session:general" | "session:message") => {
            crate::session::remote::tell(context, crate::session::remote::from_channel(message));
        }
        Some("server:jellyfin") => {
            let state = message
                .get("state")
                .cloned()
                .and_then(|state| serde_json::from_value::<JellyfinHealthState>(state).ok());
            if let (Some(state), Some(since)) = (state, message.get("since").and_then(Value::as_f64)) {
                receive_server_health(context, state, since);
            }
        }
        _ => {}
    }
    let listeners: Vec<Listener> = context.read_state(|channel: &ServerChannelState| channel.listeners.clone());
    for listener in listeners {
        listener(message);
    }
    channel_door::tell_message(context, message);
    false
}

/// L'annonce du canal de session : la version, et qui parle (comme l'en-tête
/// d'identité présenté à Jellyfin).
fn session_hello(context: &CoreContext) -> Value {
    let mut hello = json!({ "type": "session:hello", "version": SESSION_CHANNEL_VERSION });
    if let Ok(jellyfin) = context.jellyfin() {
        let identity = &jellyfin.access().identity;
        hello["deviceId"] = json!(identity.device_id);
        hello["client"] = json!(identity.client);
        hello["device"] = json!(identity.device);
        hello["appVersion"] = json!(identity.version);
    }
    hello
}
