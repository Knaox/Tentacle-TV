//! LA SOCKET DU COMPTE, en direct : le cœur la tient lui-même, au nom du
//! compte, et en tire ce que le serveur Tentacle dit d'ordinaire aux clients —
//! les rangées à rafraîchir (`home:update`) et la santé de Jellyfin
//! (`server:jellyfin`).
//!
//! La tenue de socket est celle du serveur
//! (`apps/backend/src/services/jellyfinWs.ts`) : un `KeepAlive` toutes les
//! 30 s, réponse à `ForceKeepAlive`, rouverte après 1 s, 2 s… 30 s au plus,
//! refermée après 95 s de silence. Les règles sont pures : `relay` (ce qu'un
//! évènement fait rafraîchir), `health::machine` (la santé, suivie dans
//! `health_watch`), `health::probe` (« revenu » = son `Id`).
//!
//! Avec un serveur Tentacle, rien à tenir ici : c'est SON canal qui relaie.

use std::rc::Rc;

use serde_json::Value;

use super::health_watch::tell_health;
use super::relay::{LiveRelayState, carousel_query_keys, relay_library_changed, relay_user_data_changed};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::sync::{Either, race};
use crate::host::{Socket, SocketEvent, SocketMessage, TaskHandle};
use crate::library::LibraryEvent;
use crate::library::health::machine::{HealthInput, HealthMachine};
use crate::library::health::outage::{JellyfinHealth, JellyfinHealthState};
use crate::session::remote::from_jellyfin;

const INITIAL_BACKOFF_MS: u64 = 1_000;
const MAX_BACKOFF_MS: u64 = 30_000;
const KEEP_ALIVE_MS: u64 = 30_000;
const SILENCE_MAX_MS: u64 = 95_000;
const KEEP_ALIVE: &str = r#"{"MessageType":"KeepAlive"}"#;

/// Ce que le domaine retient de sa veille en direct.
#[derive(Default)]
pub struct LiveState {
    /// Change à chaque départ et à chaque arrêt : une veille d'avant s'éteint.
    generation: u64,
    pub running: bool,
    relay: LiveRelayState,
    /// La santé de Jellyfin telle que les lecteurs la lisent.
    pub health: JellyfinHealth,
    pub(super) machine: Option<HealthMachine>,
    pub(super) probe: Option<TaskHandle>,
    socket: Option<Rc<dyn Socket>>,
}

impl LiveState {
    /// Un geste du compte vient d'être dit (`gesture`) : l'écho de Jellyfin est un doublon.
    pub(super) fn note_user_data(&mut self, user_id: &str, now: i64) {
        self.relay.last_user_data_at.insert(user_id.to_owned(), now);
    }
}

pub(super) fn is_current(context: &CoreContext, generation: u64) -> bool {
    context.read_state(|live: &LiveState| live.running && live.generation == generation)
}

/// Démarre la veille en direct ; sans effet si elle tourne déjà. Rend `false`
/// quand il n'y a rien à tenir (session par le serveur, pas de socket).
pub fn start(context: &CoreContext) -> bool {
    let Some(request) = context.jellyfin().ok().and_then(|jellyfin| jellyfin.socket_request()) else {
        return false;
    };
    drop(request);
    let now = context.now_ms();
    let generation = context.with_state(|live: &mut LiveState| {
        if live.running {
            return None;
        }
        live.generation += 1;
        live.running = true;
        live.machine = Some(HealthMachine::new(now));
        Some(live.generation)
    });
    if let Some(generation) = generation {
        let task = context.clone();
        context.tasks.spawn(async move { watch(task, generation).await });
    }
    true
}

/// Arrête la veille : la socket se ferme, plus de sonde.
pub fn stop(context: &CoreContext) {
    let (socket, probe) = context.with_state(|live: &mut LiveState| {
        live.generation += 1;
        live.running = false;
        (live.socket.take(), live.probe.take())
    });
    if let Some(probe) = probe {
        probe.cancel();
    }
    if let Some(socket) = socket {
        socket.close(1000);
    }
}

/// La boucle de la socket : ouvrir, servir, rouvrir — tant que la veille est celle-ci.
async fn watch(context: CoreContext, generation: u64) {
    let mut backoff = INITIAL_BACKOFF_MS;
    let mut opened = false;
    while is_current(&context, generation) {
        let Some(request) = context.jellyfin().ok().and_then(|jellyfin| jellyfin.socket_request()) else {
            break;
        };
        if let Ok(socket) = context.host.sockets.connect(request).await {
            backoff = INITIAL_BACKOFF_MS;
            context.with_state(|live: &mut LiveState| live.socket = Some(socket.clone()));
            tell_health(&context, generation, HealthInput::SocketOpened);
            // L'appareil se dit pilotable : sans quoi aucun tableau de bord ne le commande (`session/remote.rs`).
            crate::session::remote::declare_capabilities(&context);
            // Tombée d'elle-même : ce qui s'est dit entre-temps est perdu.
            if std::mem::replace(&mut opened, true) {
                super::announcements::catch_up_direct(&context);
            }
            serve(&context, generation, &socket).await;
            context.with_state(|live: &mut LiveState| live.socket = None);
        }
        if !is_current(&context, generation) {
            break;
        }
        tell_health(&context, generation, HealthInput::SocketLost);
        context.timers.wait(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF_MS);
    }
}

/// Sert une socket ouverte jusqu'à sa fin (ou 95 s de silence).
async fn serve(context: &CoreContext, generation: u64, socket: &Rc<dyn Socket>) {
    let clock = &context.host.clock;
    let mut last_message = clock.monotonic_ms();
    let mut next_keep_alive = last_message + KEEP_ALIVE_MS;
    loop {
        let wait = next_keep_alive.saturating_sub(clock.monotonic_ms());
        match race(socket.receive(), context.timers.wait(wait)).await {
            Either::First(SocketEvent::Closed(_)) => return,
            Either::First(SocketEvent::Message(message)) => {
                last_message = clock.monotonic_ms();
                if let Some(text) = message.as_text() {
                    on_message(context, generation, socket, text);
                }
            }
            Either::Second(()) => {
                let now = clock.monotonic_ms();
                if !is_current(context, generation) || now.saturating_sub(last_message) > SILENCE_MAX_MS {
                    socket.close(1000);
                    return;
                }
                let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
                next_keep_alive = now + KEEP_ALIVE_MS;
            }
        }
    }
}

/// Un message que Jellyfin a remis à l'AUTRE socket de l'appareil (celle de Watch Together en
/// direct) : il vaut ici comme s'il était arrivé sur celle-ci.
pub fn relayed_message(context: &CoreContext, socket: &Rc<dyn Socket>, text: &str) {
    let generation = context.read_state(|live: &LiveState| live.running.then_some(live.generation));
    if let Some(generation) = generation {
        on_message(context, generation, socket, text);
    }
}

fn on_message(context: &CoreContext, generation: u64, socket: &Rc<dyn Socket>, text: &str) {
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return;
    };
    let data = message.get("Data").unwrap_or(&Value::Null);
    let now = context.now_ms();
    let announce = |state| tell_health(context, generation, HealthInput::Announce { state });
    match message.get("MessageType").and_then(Value::as_str) {
        Some("ForceKeepAlive") => {
            let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
        }
        Some("ServerRestarting") => announce(JellyfinHealthState::Restarting),
        Some("ServerShuttingDown") => announce(JellyfinHealthState::ShuttingDown),
        Some("LibraryChanged") => {
            let carousels = context.with_state(|live: &mut LiveState| relay_library_changed(&mut live.relay, now));
            // La liste des bibliothèques et leurs comptes ne valent plus (`["libraries"]` du web).
            crate::library::remote::libraries_memo::forget(context);
            refresh(context, None, carousels);
        }
        Some("UserDataChanged") => {
            let relayed =
                context.with_state(|live: &mut LiveState| relay_user_data_changed(&mut live.relay, data, now));
            // Les listes de séries gardées pour les cartes ne valent plus.
            crate::library::remote::cards::forget_lists(context);
            if let Some((user_id, carousels)) = relayed {
                refresh(context, Some(user_id), carousels);
            }
        }
        // En direct, un tableau de bord commande cet appareil, ou lui écrit (`session/remote.rs`).
        Some("Playstate" | "GeneralCommand") => crate::session::remote::tell(context, from_jellyfin(&message)),
        // Jellyfin ne remet un message qu'à UNE socket de l'appareil (la plus récemment active) :
        // celui de SyncPlay arrivé ici est à Watch Together en direct, qui tient l'autre (K-11).
        Some(kind) if kind.starts_with("SyncPlay") => {
            crate::watch_together::direct::channel::on_message(context, socket, text);
        }
        _ => {}
    }
}

/// Dit aux clients les rangées à rafraîchir — ce que `home:update` leur dit
/// avec un serveur Tentacle.
fn refresh(context: &CoreContext, user_id: Option<String>, carousels: &[&'static str]) {
    if carousels.is_empty() {
        return;
    }
    context.events.emit(&Event::Library(LibraryEvent::HomeUpdate {
        user_id,
        query_keys: carousels
            .iter()
            .flat_map(|carousel| carousel_query_keys(carousel))
            .collect(),
        carousels: carousels.iter().map(|carousel| (*carousel).to_owned()).collect(),
    }));
}
