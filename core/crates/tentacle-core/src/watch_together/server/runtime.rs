//! La séance AVEC serveur tenue par le cœur : ouverte par un écran, elle lit
//! les `wt:*` du canal du serveur que le cœur tient déjà
//! (`library::live::server_channel`), garde l'état (réducteur porté), et dit
//! la vue aux clients (`watchTogether/session`) avec ce qui change à l'écran.
//!
//! Les clients qui tiennent encore leur propre socket (mobile, ancien web)
//! n'ouvrent pas cette séance : ils gardent leur chemin le temps de la bascule.

use serde_json::{Value, json};

use super::super::WatchTogetherEvent;
use super::super::chat::runtime as chat;
use super::super::constants::{WT_CLOCK_BURST_COUNT, WT_CLOCK_BURST_SPACING_MS, WT_TOAST_BURST_MS};
use super::super::drive::seat;
use super::super::engine::EngineProps;
use super::super::messages::WtServerMessage;
use super::super::model::{WtInvite, WtRoomState};
use super::super::playback_link::remote_dismissal_of;
use super::super::room_state::{WtAction, WtFollow, WtToastEffect};
use super::inbound::{Inbound, receive};
use super::rest;
use super::state::WtServer;
use super::view::{direct_view, server_view};
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::library::live::server_channel;
use crate::session::SessionMode;

/// Pas de séance avec serveur ici : la session est directe, ou personne n'est connecté.
pub const REFUSAL_NO_SERVER: &str = "wt_no_server";

/// La séance AVEC serveur tourne : ouverte, et la session passe bien par un serveur Tentacle (en direct, le
/// groupe est celui de Jellyfin — jamais la salle d'un serveur quitté).
pub fn is_running(context: &CoreContext) -> bool {
    is_open(context) && context.session.mode() == Some(SessionMode::Server)
}

/// Un écran l'a ouverte, et rien ne l'a fermée.
pub(in crate::watch_together) fn is_open(context: &CoreContext) -> bool {
    context.read_state(|server: &WtServer| server.running)
}

/// La salle de la séance tenue par le cœur ; rien hors d'un groupe.
pub fn room(context: &CoreContext) -> Option<WtRoomState> {
    context.read_state(|server: &WtServer| server.room().cloned())
}

/// Le canal du serveur est-il ouvert ? `None` : le cœur ne tient pas la séance (le client a sa socket).
pub fn channel_open(context: &CoreContext) -> Option<bool> {
    is_running(context).then(|| {
        context.read_state(|channel: &server_channel::ServerChannelState| {
            channel.status == server_channel::ChannelStatus::Open
        })
    })
}

/// Les propriétés d'un rendu du moteur : quand le cœur tient la séance avec le serveur, la salle et
/// le compte sont les siens — le lecteur ne dit que son titre.
pub fn effective_props(context: &CoreContext, props: EngineProps) -> EngineProps {
    if !is_running(context) {
        return props;
    }
    let room = room(context);
    EngineProps {
        is_in_group: room.is_some(),
        room,
        self_id: context.session.user_id(),
        ..props
    }
}

/// Dit la vue de la séance, avec ce qui change à l'écran.
pub fn say(context: &CoreContext, toasts: Vec<WtToastEffect>, follow: Option<WtFollow>, invite: Option<WtInvite>) {
    let now = context.now_ms() as f64;
    let toasts: Vec<WtToastEffect> = context.with_state(|server: &mut WtServer| {
        toasts
            .into_iter()
            .filter(|toast| server.may_say(toast.burst_key.as_deref(), now, WT_TOAST_BURST_MS))
            .collect()
    });
    let view = if context.session.mode() == Some(SessionMode::Direct) {
        direct_view(context, super::super::lobby::known_access(context))
    } else {
        server_view(context)
    };
    if context.session.mode() == Some(SessionMode::Server) {
        let group_id = context.read_state(|server: &WtServer| server.room().map(|room| room.group_id.clone()));
        chat::on_room(context, group_id.as_deref());
        // L'affinité suit la salle : une autre salle repart de zéro, et se relit.
        super::super::affinity::on_room(context, group_id.as_deref());
        // Le moteur de synchronisation relit la salle (rien sans siège installé).
        let _ = seat::rerender(context);
    }
    let event = WatchTogetherEvent::Session {
        view: Box::new(view),
        toasts,
        follow,
        invite,
    };
    context.events.emit(&Event::WatchTogether(event));
}

/// Ouvre la séance : le canal du serveur, puis l'état relu par REST.
pub async fn open(context: &CoreContext) -> Result<(), Refusal> {
    if context.session.mode() != Some(SessionMode::Server) {
        return Err(Refusal(REFUSAL_NO_SERVER));
    }
    let subscribe = context.with_state(|server: &mut WtServer| {
        server.running = true;
        !std::mem::replace(&mut server.listening, true)
    });
    if subscribe {
        let listener = context.clone();
        server_channel::subscribe(context, move |message| on_channel(&listener, message));
    }
    server_channel::start(context);
    resync(context, true).await;
    Ok(())
}

/// Ferme la séance : plus rien n'est lu, la vue redevient inerte.
pub fn close(context: &CoreContext) {
    forget(context);
    say(context, Vec::new(), None, None);
}

/// Oublie la séance sans rien en dire (la session n'est déjà plus la sienne).
pub(in crate::watch_together) fn forget(context: &CoreContext) {
    set_clock_sampling(context, None);
    context.with_state(|server: &mut WtServer| {
        *server = WtServer {
            listening: server.listening,
            ..WtServer::default()
        };
    });
}

/// Relit par REST ce que la socket ne redira pas : l'accès, les invitations, le groupe, l'avis « ailleurs ».
async fn resync(context: &CoreContext, full: bool) {
    let access = rest::access(context).await.ok();
    context.with_state(|server: &mut WtServer| server.access = access.or(server.access));
    let allowed = access.is_some_and(super::super::presentation::may_join);
    if allowed {
        if let Ok(invites) = rest::my_invites(context).await {
            context.with_state(|server: &mut WtServer| server.apply(WtAction::SetInvites { invites }));
        }
        let in_room = context.read_state(|server: &WtServer| server.room().is_some());
        if (full || !in_room)
            && let Ok(Some(room)) = rest::my_group(context).await
        {
            context.with_state(|server: &mut WtServer| server.apply(WtAction::SetRoom { room: Some(room) }));
        }
        let in_room = context.read_state(|server: &WtServer| server.room().is_some());
        if !in_room
            && context.capabilities.server_has("watchTogether.deviceMembership")
            && let Ok(found) = rest::elsewhere(context).await
        {
            context.with_state(|server: &mut WtServer| server.elsewhere = found);
        }
    }
    say(context, Vec::new(), None, None);
}

/// Un message du canal du serveur.
fn on_channel(context: &CoreContext, message: &Value) {
    if !is_running(context) {
        return;
    }
    match message.get("type").and_then(Value::as_str) {
        Some("auth_ok") => {
            // Une REconnexion : l'état frais du groupe, et ce que la socket ne redira pas.
            let reconnected =
                context.with_state(|server: &mut WtServer| std::mem::replace(&mut server.seen_open, true));
            if context.read_state(|server: &WtServer| server.room().is_some()) {
                server_channel::send(context, &json!({ "type": "wt:syncRequest" }));
            }
            // Une (ré)ouverture : le moteur redit où en est son lecteur (un « prêt » perdu gèlerait la salle).
            let _ = seat::channel_status(context, false);
            let _ = seat::channel_status(context, true);
            if reconnected {
                let task = context.clone();
                context.tasks.spawn(async move { resync(&task, false).await });
                // Une coupure a pu manquer des états de l'affinité : la relire.
                super::super::affinity::refresh(context);
            }
        }
        Some("pong") => {
            let read = |name: &str| message.get(name).and_then(Value::as_f64);
            if let (Some(sent_at), Some(server_time)) = (read("t"), read("serverTime")) {
                let _ = seat::clock_sample(context, sent_at, server_time, context.now_ms() as f64);
            }
        }
        Some("wt:affinity") => super::super::affinity::on_message(context, message),
        Some(kind) if kind.starts_with("wt:") => {
            let self_id = context.session.user_id().unwrap_or_default();
            let parsed = WtServerMessage::parse(message);
            if let Some(dismissal) = remote_dismissal_of(&parsed) {
                if !crate::playback::session::dismissed_in_room(context, dismissal) {
                    let event = WatchTogetherEvent::RemoteDismiss { dismissal };
                    context.events.emit(&Event::WatchTogether(event));
                }
            }
            if chat::receive(context, &parsed, &self_id) {
                return;
            }
            let inbound: Inbound = context.with_state(|server: &mut WtServer| receive(server, parsed, &self_id));
            // Le moteur de synchronisation lit les mêmes messages.
            let _ = seat::channel_message(context, message);
            if inbound.resync {
                server_channel::send(context, &json!({ "type": "wt:syncRequest" }));
            }
            if inbound.access_revoked {
                let task = context.clone();
                context.tasks.spawn(async move { resync(&task, false).await });
            }
            // Un match lancé par un autre pendant que je swipais : son lancement m'emmène.
            let follow = inbound.follow.map(|mut follow| {
                if !follow.first_launch && super::super::affinity::follows_launch(context) {
                    follow.first_launch = true;
                }
                follow
            });
            if inbound.changed || !inbound.toasts.is_empty() {
                say(context, inbound.toasts, follow, inbound.invite);
            }
        }
        _ => {}
    }
}

/// Le moteur veut écrire au groupe : par le canal du serveur que le cœur tient.
pub fn send(context: &CoreContext, message: &Value) -> bool {
    server_channel::send(context, message)
}

/// Le moteur veut un échantillon d'horloge : un ping horodaté, la réponse revient en `pong`.
pub fn sample_clock(context: &CoreContext) {
    let now = context.now_ms() as f64;
    server_channel::send(context, &json!({ "type": "ping", "t": now }));
}

/// LA REPRISE : l'app revient devant, dans une salle. Une connexion restée ouverte a pu dormir sans rien recevoir : la salle
/// se redemande. L'horloge du téléphone a pu dériver : elle se remesure. (Rouverte, elle fait les deux d'elle-même.)
pub fn app_back(context: &CoreContext) {
    if !is_running(context) || room(context).is_none() || channel_open(context) != Some(true) {
        return;
    }
    server_channel::send(context, &json!({ "type": "wt:syncRequest" }));
    for rank in 0..WT_CLOCK_BURST_COUNT {
        let task = context.clone();
        let _ = context
            .timers
            .after(u64::from(rank) * WT_CLOCK_BURST_SPACING_MS as u64, move || {
                sample_clock(&task)
            });
    }
}

/// La cadence des pings le temps d'une séance (`None` : le seul ping du canal, toutes les 30 s).
pub fn set_clock_sampling(context: &CoreContext, period_ms: Option<f64>) {
    let previous = context.with_state(|server: &mut WtServer| server.sampling.take());
    if let Some(previous) = previous {
        previous.cancel();
    }
    let Some(period) = period_ms.filter(|period| *period >= 1.0) else {
        return;
    };
    let task = context.clone();
    let handle = context.timers.every(period as u64, move || sample_clock(&task));
    context.with_state(|server: &mut WtServer| server.sampling = Some(handle));
}
