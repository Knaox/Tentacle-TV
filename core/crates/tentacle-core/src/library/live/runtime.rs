//! LA SOCKET DU COMPTE, en direct : le cœur la tient lui-même, au nom du
//! compte, et en tire ce que le serveur Tentacle dit d'ordinaire aux clients —
//! les rangées à rafraîchir (`home:update`) et la santé de Jellyfin
//! (`server:jellyfin`).
//!
//! La tenue de socket est celle du serveur
//! (`apps/backend/src/services/jellyfinWs.ts`) : un `KeepAlive` toutes les
//! 30 s, réponse à `ForceKeepAlive`, rouverte après 1 s, 2 s… 30 s au plus,
//! refermée après 95 s de silence. Les règles sont pures : `relay` (ce qu'un
//! évènement fait rafraîchir), `health::machine` (la santé), `health::probe`
//! (« revenu » = son `Id`).
//!
//! Avec un serveur Tentacle, rien à tenir ici : c'est SON canal qui relaie.

use std::rc::Rc;

use serde_json::Value;

use super::relay::{LiveRelayState, carousel_query_keys, relay_library_changed, relay_user_data_changed};
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::sync::{Either, race};
use crate::host::{HttpRequest, Socket, SocketEvent, SocketMessage, TaskHandle};
use crate::jellyfin::auth_header;
use crate::library::LibraryEvent;
use crate::library::health::machine::{HealthAction, HealthInput, HealthMachine};
use crate::library::health::outage::{JellyfinHealth, JellyfinHealthState, receive_jellyfin_health};
use crate::library::health::probe::{ProbeVerdict, classify_auth_probe, classify_probe};
use crate::session::remote::from_jellyfin;

const INITIAL_BACKOFF_MS: u64 = 1_000;
const MAX_BACKOFF_MS: u64 = 30_000;
const KEEP_ALIVE_MS: u64 = 30_000;
const SILENCE_MAX_MS: u64 = 95_000;
const PROBE_TIMEOUT_MS: u32 = 3_000;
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
    machine: Option<HealthMachine>,
    probe: Option<TaskHandle>,
    socket: Option<Rc<dyn Socket>>,
}

impl LiveState {
    /// Un geste du compte vient d'être dit (`gesture`) : l'écho de Jellyfin est un doublon.
    pub(super) fn note_user_data(&mut self, user_id: &str, now: i64) {
        self.relay.last_user_data_at.insert(user_id.to_owned(), now);
    }
}

fn is_current(context: &CoreContext, generation: u64) -> bool {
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

/// Applique ce qui arrive à la machine de santé ; dit aux clients l'état s'il
/// a changé ; rend ce qu'il faut faire ensuite.
fn step_health(context: &CoreContext, input: HealthInput) -> HealthAction {
    let now = context.now_ms();
    let (changed, action) = context.with_state(|live: &mut LiveState| {
        let machine = live.machine.get_or_insert_with(|| HealthMachine::new(now));
        let before = machine.state;
        let action = machine.apply(input, now);
        if machine.state == before {
            return (None, action);
        }
        let (state, since) = (machine.state, machine.since);
        if let Some(health) = receive_jellyfin_health(&live.health, state, since as f64, now as f64) {
            live.health = health;
        }
        (Some(live.health), action)
    });
    if let Some(health) = changed {
        context
            .events
            .emit(&Event::Library(LibraryEvent::JellyfinHealth { health }));
    }
    action
}

/// Ce qui arrive à la santé hors d'une sonde : lance (ou relance) la sonde s'il le faut.
fn tell_health(context: &CoreContext, generation: u64, input: HealthInput) {
    let first_delay = match step_health(context, input) {
        HealthAction::Schedule { delay_ms } => delay_ms.max(0) as u64,
        HealthAction::ProbeNow => 0,
        HealthAction::None | HealthAction::Stop => return,
    };
    let task = context.clone();
    let probing = context
        .tasks
        .spawn(async move { probe_until_settled(task, generation, first_delay).await });
    if let Some(previous) = context.with_state(|live: &mut LiveState| live.probe.replace(probing)) {
        previous.cancel();
    }
}

/// La boucle de la sonde : attendre, sonder, écouter la machine — jusqu'à ce
/// qu'elle dise d'arrêter.
async fn probe_until_settled(context: CoreContext, generation: u64, first_delay: u64) {
    let mut delay = first_delay;
    loop {
        if delay > 0 {
            context.timers.wait(delay).await;
        }
        if !is_current(&context, generation) {
            return;
        }
        let verdict = probe(&context).await;
        match step_health(&context, HealthInput::Probe { verdict }) {
            HealthAction::Schedule { delay_ms } => delay = delay_ms.max(0) as u64,
            HealthAction::None | HealthAction::ProbeNow | HealthAction::Stop => return,
        }
    }
}

/// Jellyfin est-il là ? `/System/Info/Public` doit rendre son `Id` ; puis,
/// deuxième preuve, l'appel authentifié doit répondre (même par un refus).
/// Sans reprise ni guet de session : une sonde ne compte pas comme un usage.
async fn probe(context: &CoreContext) -> ProbeVerdict {
    let Ok(jellyfin) = context.jellyfin() else {
        return ProbeVerdict::Fail;
    };
    let none: [(&str, &str); 0] = [];
    let ask = |path: &str| HttpRequest::get(jellyfin.url(path, &none)).timeout(PROBE_TIMEOUT_MS);
    let Ok(public) = context.host.http.send(ask("/System/Info/Public")).await else {
        return ProbeVerdict::Fail;
    };
    let verdict = classify_probe(i32::from(public.status), &String::from_utf8_lossy(&public.body));
    let access = jellyfin.access();
    let (ProbeVerdict::Ok, Some(token)) = (verdict, access.token.as_deref()) else {
        return verdict;
    };
    let authenticated = ask("/System/Info").header("Authorization", auth_header(&access.identity, Some(token)));
    match context.host.http.send(authenticated).await {
        Ok(response) => classify_auth_probe(i32::from(response.status)),
        Err(_) => ProbeVerdict::Fail,
    }
}

/// La santé de Jellyfin DITE par le serveur Tentacle (`server:jellyfin`) : le
/// même état, le même évènement qu'en direct.
pub fn receive_server_health(context: &CoreContext, state: JellyfinHealthState, since: f64) {
    let now = context.now_ms() as f64;
    let changed = context.with_state(|live: &mut LiveState| {
        let next = receive_jellyfin_health(&live.health, state, since, now)?;
        live.health = next;
        Some(next)
    });
    if let Some(health) = changed {
        context
            .events
            .emit(&Event::Library(LibraryEvent::JellyfinHealth { health }));
        // Arrêté ou revenu : la connectivité se vérifie tout de suite (H-9, `erreurs`).
        if crate::library::health::outage::health_wants_connectivity_probe(health.state) {
            crate::connectivity::monitor::probe_now(context, true);
        }
    }
}
