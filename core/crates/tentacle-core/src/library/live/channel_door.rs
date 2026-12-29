//! LE CANAL DU SERVEUR, prêté à ce qui vit encore hors du moteur : sur un téléphone, Watch Together, la Famille, les droits
//! et les réglages d'un autre appareil se lisent encore en TypeScript. Ils tenaient une DEUXIÈME socket, avec son battement
//! et son annonce : deux séances pour un appareil, la radio réveillée deux fois. Ici, ils lisent les messages du canal du
//! moteur tels quels, et y écrivent.
//!
//! Tant que l'app le lit, il reste ouvert, app derrière comprise : c'est ce que faisait la socket d'avant. Ce que le système
//! endort avec elle se rouvre au retour (`server_channel::wake`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::server_channel::{self, ChannelStatus, ServerChannelState};
use crate::context::CoreContext;
use crate::door::Event;
use crate::library::LibraryEvent;
use crate::watch_together::server::runtime as company;

#[derive(Default)]
struct ChannelUse {
    /// L'app est derrière (`liveStop`).
    away: bool,
    /// L'app lit les messages.
    relayed: bool,
    /// Les battements envoyés par l'app : eux seuls lui sont rendus.
    pings: Vec<Value>,
    /// Ce que le serveur a dit de CETTE connexion en l'ouvrant (`GREETINGS`), redit à l'app qui s'abonne après.
    greetings: Vec<Value>,
}

/// Dits une fois, à l'ouverture : qui les manque croit le canal sans suivi (les rapports d'un film repartiraient en HTTP, à
/// côté) ou Jellyfin présent. Le moteur ouvre au lancement, avant le premier écran.
const GREETINGS: [&str; 2] = ["session:ready", "server:jellyfin"];

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ChannelIntent {
    /// L'app lit le canal, ou plus.
    #[serde(rename = "channelRelay")]
    ChannelRelay { on: bool },
    /// Écrit au serveur, tel quel.
    #[serde(rename = "channelSend")]
    ChannelSend {
        #[ts(type = "Record<string, unknown>")]
        message: Value,
    },
    /// Le serveur est revenu : rouvrir sans attendre.
    #[serde(rename = "channelRetry")]
    ChannelRetry {},
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum ChannelAnswer {
    #[serde(rename = "channelRelay")]
    ChannelRelay(ChannelStatus),
    /// `false` : le canal n'est pas ouvert, rien n'est parti.
    #[serde(rename = "channelSend")]
    ChannelSend(bool),
    #[serde(rename = "channelRetry")]
    ChannelRetry(ChannelStatus),
}

fn emit(context: &CoreContext, event: LibraryEvent) {
    context.events.emit(&Event::Library(event));
}

fn status(context: &CoreContext) -> ChannelStatus {
    context.read_state(|channel: &ServerChannelState| channel.status)
}

pub fn handle(context: &CoreContext, intent: ChannelIntent) -> ChannelAnswer {
    match intent {
        ChannelIntent::ChannelRelay { on } => {
            let greetings = context.with_state(|channel: &mut ChannelUse| {
                let listened = std::mem::replace(&mut channel.relayed, on);
                if on && !listened {
                    channel.greetings.clone()
                } else {
                    Vec::new()
                }
            });
            settle(context);
            // L'état d'abord : une app à qui l'on dit « ouvert » oublie ce qu'elle savait de la connexion d'avant.
            if !greetings.is_empty() {
                emit(
                    context,
                    LibraryEvent::ChannelStatus {
                        status: status(context),
                    },
                );
            }
            for message in greetings {
                emit(context, LibraryEvent::ChannelMessage { message });
            }
            ChannelAnswer::ChannelRelay(status(context))
        }
        ChannelIntent::ChannelSend { message } => {
            if message["type"] == "ping" {
                context.with_state(|channel: &mut ChannelUse| channel.pings.push(message["t"].clone()));
            }
            ChannelAnswer::ChannelSend(server_channel::send(context, &message))
        }
        ChannelIntent::ChannelRetry {} => {
            server_channel::retry(context);
            ChannelAnswer::ChannelRetry(status(context))
        }
    }
}

/// Ouvre tant que l'app lit, ou que cet appareil est dans une salle « Regarder ensemble » : un film y continue app derrière
/// (image dans l'image, son seul), et la salle l'attendrait. Sinon, il suit l'app : ouvert devant (`liveStart`), fermé derrière.
fn settle(context: &CoreContext) {
    let (away, read) = context.read_state(|channel: &ChannelUse| (channel.away, channel.relayed));
    if read || company::room(context).is_some() {
        server_channel::start(context);
    } else if away {
        server_channel::stop(context);
    }
}

/// L'app passe derrière (`liveStop`), ou revient (`liveStart`).
pub(super) fn app_away(context: &CoreContext, away: bool) {
    context.with_state(|channel: &mut ChannelUse| channel.away = away);
    settle(context);
    if !away {
        server_channel::wake(context);
        company::app_back(context);
    }
}

/// Le serveur avait fermé le canal pour de bon (compte bloqué) ; revenu, il se rouvre pour qui s'en servait.
pub(crate) fn reopen(context: &CoreContext) {
    if !context.read_state(|channel: &ChannelUse| channel.away && !channel.relayed) {
        server_channel::start(context);
    }
    settle(context);
}

pub(super) fn tell_status(context: &CoreContext, status: ChannelStatus) {
    let read = context.with_state(|channel: &mut ChannelUse| {
        // Les réponses d'une connexion coupée ne viendront plus.
        channel.pings.clear();
        channel.greetings.clear();
        channel.relayed
    });
    if read {
        emit(context, LibraryEvent::ChannelStatus { status });
    }
}

/// Un message du serveur, à l'app qui lit. La réponse à un battement du MOTEUR ne lui dit rien : elle ne la réveille pas.
pub(super) fn tell_message(context: &CoreContext, message: &Value) {
    let hers = context.with_state(|channel: &mut ChannelUse| {
        if GREETINGS.iter().any(|kind| message["type"] == *kind) {
            channel.greetings.retain(|known| known["type"] != message["type"]);
            channel.greetings.push(message.clone());
        }
        if message["type"] == "pong" {
            let asked = channel.pings.iter().position(|t| *t == message["t"]);
            if let Some(at) = asked {
                channel.pings.drain(..=at);
            }
            return channel.relayed && asked.is_some();
        }
        channel.relayed
    });
    if hers {
        emit(
            context,
            LibraryEvent::ChannelMessage {
                message: message.clone(),
            },
        );
    }
}
