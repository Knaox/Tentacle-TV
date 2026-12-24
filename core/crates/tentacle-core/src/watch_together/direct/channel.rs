//! Le CANAL en direct : la socket de Jellyfin, le temps d'une séance — l'ouvrir, la remplacer, la
//! fermer, et ce que ses messages font à la salle. Sa tenue : `line`.

use std::rc::Rc;

use serde_json::Value;

use super::super::WatchTogetherEvent;
use super::super::clock_sync::ClockSync;
use super::super::drive::seat;
use super::super::messages::WtServerMessage;
use super::super::syncplay::{GroupUpdate, RoomChange, SendCommand, SyncPlayAdapter};
use super::state::WtDirect;
use super::{line, outbox, witness};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::{Socket, SocketMessage};

pub(super) const KEEP_ALIVE: &str = r#"{"MessageType":"KeepAlive"}"#;
/// Le temps laissé à la socket pour s'ouvrir avant un geste de séance.
const OPEN_TIMEOUT_MS: u64 = 5_000;
const OPEN_POLL_MS: u64 = 20;

/// Pas de séance en direct ici : la session passe par un serveur Tentacle, ou personne n'est connecté.
pub const REFUSAL_UNAVAILABLE: &str = "wt_direct_unavailable";
/// La socket de Jellyfin ne s'est pas ouverte à temps.
pub const REFUSAL_CHANNEL_CLOSED: &str = "wt_channel_closed";

/// Démarre le canal ; sans effet s'il tourne déjà.
pub fn start(context: &CoreContext) -> Result<(), Refusal> {
    let jellyfin = context.jellyfin()?;
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    if jellyfin.socket_request().is_none() {
        return Err(Refusal(REFUSAL_UNAVAILABLE));
    }
    let device = jellyfin.access().identity.device_id.clone();
    let generation = context.with_state(|direct: &mut WtDirect| {
        if direct.running {
            return None;
        }
        direct.generation += 1;
        direct.running = true;
        direct.adapter = Some(SyncPlayAdapter::new(
            session.user.id.clone(),
            session.user.name.clone(),
            device,
        ));
        direct.clock = ClockSync::default();
        direct.said = None;
        (direct.watched, direct.led_to, direct.program) = (None, None, None);
        direct.restored_at = f64::NEG_INFINITY;
        direct.entering = None;
        direct.reopened_at = f64::NEG_INFINITY;
        Some(direct.generation)
    });
    if let Some(generation) = generation {
        launch_watch(context, generation);
    }
    Ok(())
}

fn launch_watch(context: &CoreContext, generation: u64) {
    let task = context.clone();
    context.tasks.spawn(async move { line::watch(task, generation).await });
    outbox::start_clock(context, generation);
}

/// Remplace la socket, tout de suite : elle est ouverte mais ne dit plus rien. Le groupe est gardé — la
/// nouvelle y revient à l'ouverture.
pub(super) fn reopen(context: &CoreContext) {
    let now = context.now_ms() as f64;
    let (generation, socket, sampling) = context.with_state(|direct: &mut WtDirect| {
        direct.generation += 1;
        direct.reopened_at = now;
        (direct.generation, direct.socket.take(), direct.sampling.take())
    });
    if let Some(sampling) = sampling {
        sampling.cancel();
    }
    if let Some(socket) = socket {
        socket.close(1000);
    }
    let _ = seat::channel_status(context, false);
    launch_watch(context, generation);
}

/// Demande un signe de vie à Jellyfin (il répond à chaque `KeepAlive`) ; faux sans socket.
pub(super) fn ping(context: &CoreContext) -> bool {
    let socket = context.read_state(|direct: &WtDirect| direct.socket.clone());
    socket.is_some_and(|socket| socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned())).is_ok())
}

/// Arrête le canal : la socket se ferme, l'horloge n'est plus relevée, la salle est oubliée.
pub fn stop(context: &CoreContext) {
    let (socket, sampling, had_room) = context.with_state(|direct: &mut WtDirect| {
        direct.generation += 1;
        direct.running = false;
        direct.entering = None;
        direct.calls.clear();
        let had_room = direct.adapter.take().is_some_and(|adapter| adapter.room().is_some());
        (direct.socket.take(), direct.sampling.take(), had_room)
    });
    if let Some(sampling) = sampling {
        sampling.cancel();
    }
    if let Some(socket) = socket {
        socket.close(1000);
    }
    let _ = seat::channel_status(context, false);
    if had_room {
        say_room(context, None, "left", true);
    }
    seat::rerender(context);
}

/// Attend que la socket soit ouverte (les mises à jour du groupe n'arrivent que par elle).
pub async fn opened(context: &CoreContext) -> Result<(), Refusal> {
    let mut waited = 0;
    while !context.read_state(|direct: &WtDirect| direct.socket.is_some()) {
        if waited >= OPEN_TIMEOUT_MS || !super::state::is_running(context) {
            return Err(Refusal(REFUSAL_CHANNEL_CLOSED));
        }
        context.timers.wait(OPEN_POLL_MS).await;
        waited += OPEN_POLL_MS;
    }
    Ok(())
}

/// Un message de la socket : seuls ceux de SyncPlay intéressent ce canal.
pub fn on_message(context: &CoreContext, socket: &Rc<dyn Socket>, text: &str) {
    let Ok(message) = serde_json::from_str::<Value>(text) else {
        return;
    };
    let data = message.get("Data").unwrap_or(&Value::Null);
    let now = context.now_ms() as f64;
    let read = |apply: &dyn Fn(&mut SyncPlayAdapter, f64) -> Option<RoomChange>| {
        context.with_state(|direct: &mut WtDirect| {
            let server_now = direct.clock.server_now(now);
            let adapter = direct.adapter.as_mut()?;
            let had_room = adapter.room().is_some();
            let change = apply(adapter, server_now);
            Some((change, had_room && adapter.room().is_none()))
        })
    };
    let outcome = match message.get("MessageType").and_then(Value::as_str) {
        Some("ForceKeepAlive") => {
            let _ = socket.send(SocketMessage::Text(KEEP_ALIVE.to_owned()));
            None
        }
        Some("SyncPlayCommand") => SendCommand::parse(data).and_then(|command| {
            let done = read(&|adapter, now| adapter.on_command(&command, now));
            witness::order_received(&command, done.as_ref().is_some_and(|(change, _)| change.is_some()));
            done
        }),
        Some("SyncPlayGroupUpdate") => GroupUpdate::parse(data).and_then(|update| {
            if let GroupUpdate::UserJoined { username } = &update {
                super::invites::greet(context, username);
            }
            witness::group_says(context, data, &update);
            read(&|adapter, now| adapter.on_group_update(&update, now))
        }),
        // Jellyfin ne remet un message qu'à UNE socket de l'appareil (la plus récemment active) : ce
        // qui n'est pas à SyncPlay (ajouts, santé du serveur) est à la bibliothèque, qui tient l'autre.
        Some(kind) if !kind.starts_with("SyncPlay") => {
            crate::library::live::runtime::relayed_message(context, socket, text);
            None
        }
        _ => None,
    };
    if outcome.is_some() {
        // La salle a peut-être changé (entrée, arrivée d'un invité) : les invitations suivent.
        super::invites::room_changed(context);
    }
    match outcome {
        Some((Some(change), _)) => publish(context, change),
        // Le groupe n'est plus : la salle se vide, le moteur sort de séance.
        Some((None, true)) => {
            say_room(context, None, "left", false);
            seat::rerender(context);
        }
        _ => {}
    }
}

fn say_room(context: &CoreContext, room: Option<super::super::model::WtRoomState>, cause: &str, own: bool) {
    let self_id = context.session.user_id().unwrap_or_default();
    let previous = context.with_state(|direct: &mut WtDirect| std::mem::replace(&mut direct.said, room.clone()));
    // Un titre est lancé : plus rien n'attend dans la salle.
    if cause == "setItem" && room.as_ref().is_some_and(|room| room.item_id.is_some()) {
        context.with_state(|direct: &mut WtDirect| direct.program = None);
    }
    let effects = room
        .as_ref()
        .map(|next| super::effects::direct_effects(previous.as_ref(), next, cause, own, &self_id));
    let (toasts, follow) = effects
        .as_ref()
        .map(|effects| (effects.toasts.clone(), effects.follow.clone()))
        .unwrap_or_default();
    if let Some(follow) = &follow {
        super::launch::led_to(context, &follow.item_id);
    }
    let event = WatchTogetherEvent::Room {
        room: room.map(Box::new),
        cause: cause.to_owned(),
        own,
        effects,
    };
    context.events.emit(&Event::WatchTogether(event));
    // La même chose dans la forme commune aux deux canaux (`session`) : un client écoute l'une OU l'autre.
    super::super::server::runtime::say(context, toasts, follow, None);
}

/// Un état de salle : dit aux clients, puis donné au moteur — l'écho de ses demandes d'abord, la séance ensuite.
fn publish(context: &CoreContext, change: RoomChange) {
    say_room(context, Some(change.state.clone()), change.cause, change.own);
    let origin_user_id = if change.own { context.session.user_id() } else { None };
    let message = WtServerMessage::State {
        state: Box::new(change.state),
        origin_user_id,
        cause: change.cause.to_owned(),
    };
    seat::room_message(context, &message);
}
