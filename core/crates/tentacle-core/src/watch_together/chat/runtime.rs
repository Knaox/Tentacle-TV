//! Le chat tenu par le cœur — pour la séance avec serveur que le cœur tient
//! (web et bureau Dioxus) : il lit `wt:chat`, `wt:chatHistory`, `wt:reaction`,
//! `wt:gif`, `wt:typing` du canal, expire réactions et aperçus, écrit avec la
//! MÊME règle de débit que le serveur, et dit « je tape » comme `useWtTyping`.

use std::collections::BTreeMap;

use serde_json::json;

use super::super::WatchTogetherEvent;
use super::super::chat_rate::{WtChatRateKind, WtRateBucket, take_rate_token};
use super::super::constants::{WT_CHAT_MAX_LENGTH, WT_TYPING_IDLE_MS, WT_TYPING_RESEND_MS};
use super::super::messages::WtServerMessage;
use super::super::reaction_bursts::WtGifRef;
use super::super::server::runtime as server;
use super::outbox::{Held, Outbox, offer};
use super::state::{ChatState, FloatingReaction};
use super::view::chat_view;
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;

/// Durée d'une réaction flottante, d'un GIF, d'un aperçu de message (ms).
pub const WT_REACTION_TTL_MS: u64 = 2_600;
pub const WT_GIF_TTL_MS: u64 = 4_200;
pub const WT_CHAT_TOAST_TTL_MS: u64 = 5_000;
/// L'attente du fil avant de le redemander (`chatHistoryRecovery.ts`).
const HISTORY_WAIT_MS: u64 = 600;
/// Le rythme auquel les « en train d'écrire » expirés s'effacent (ms).
const TYPING_PRUNE_MS: u64 = 1_000;

#[derive(Default)]
pub struct WtChat {
    pub(super) state: ChatState,
    pub(super) rates: BTreeMap<&'static str, WtRateBucket>,
    /// Les réactions et GIF au-delà du débit, et le réveil qui les fera partir (`outbox.rs`).
    pub(super) outbox: Outbox,
    pub(super) draining: [Option<TaskHandle>; 2],
    seq: u64,
    /// Ce que CET appareil dit de sa frappe.
    typing_active: bool,
    typing_sent_at: f64,
    typing_idle: Option<TaskHandle>,
    pruning: Option<TaskHandle>,
}

pub(super) fn say(context: &CoreContext) {
    let view = chat_view(context);
    context
        .events
        .emit(&Event::WatchTogether(WatchTogetherEvent::Chat { view: Box::new(view) }));
}

/// Réveille `change` dans `delay` ms ; la vue se redit si quelque chose a changé.
fn later(context: &CoreContext, delay: u64, change: impl FnOnce(&mut ChatState) -> bool + 'static) {
    let task = context.clone();
    let _ = context.timers.after(delay, move || {
        if task.with_state(|chat: &mut WtChat| change(&mut chat.state)) {
            say(&task);
        }
    });
}

/// Le groupe a changé (entrée, sortie) : le fil d'avant ne vaut plus.
pub fn on_room(context: &CoreContext, group_id: Option<&str>) {
    let changed = context.with_state(|chat: &mut WtChat| {
        if chat.state.group_id.as_deref() == group_id {
            return false;
        }
        chat.state = ChatState {
            group_id: group_id.map(str::to_owned),
            open: chat.state.open,
            ..ChatState::default()
        };
        // Ce qui attendait était pour l'autre groupe.
        chat.outbox.clear();
        chat.draining
            .iter_mut()
            .filter_map(Option::take)
            .for_each(|handle| handle.cancel());
        true
    });
    if changed {
        stop_typing(context, false);
        say(context);
        if let Some(group_id) = group_id {
            expect_history(context, group_id.to_owned());
        }
    }
}

/// Le serveur envoie le fil à l'entrée dans la salle. Perdu en route (une connexion qui se rouvre), il se redemande une fois.
/// Une salle qui vient de naître (epoch 0) n'en a pas : rien n'a pu être manqué.
fn expect_history(context: &CoreContext, group_id: String) {
    if server::room(context).is_none_or(|room| room.epoch <= 0.0) {
        return;
    }
    let task = context.clone();
    let _ = context.timers.after(HISTORY_WAIT_MS, move || {
        let missing =
            task.read_state(|chat: &WtChat| chat.state.group_id.as_ref() == Some(&group_id) && !chat.state.has_history);
        if missing {
            server::send(&task, &json!({ "type": "wt:syncRequest" }));
        }
    });
}

/// Un message du canal ; `true` s'il était au chat.
pub fn receive(context: &CoreContext, message: &WtServerMessage, self_id: &str) -> bool {
    let now = context.now_ms() as f64;
    match message {
        WtServerMessage::ChatHistory { group_id, messages } => {
            context.with_state(|chat: &mut WtChat| chat.state.history(group_id.clone(), messages.clone()));
        }
        WtServerMessage::Chat { message } => {
            let from_self = message.user_id == self_id;
            context.with_state(|chat: &mut WtChat| chat.state.message(message.clone(), from_self));
            // Sans effet si aucun aperçu n'a été créé (panneau ouvert, message de soi, déjà connu).
            let id = message.id.clone();
            later(context, WT_CHAT_TOAST_TTL_MS, move |state| state.expire_toast(&id));
        }
        WtServerMessage::Reaction {
            user_id,
            username,
            emoji,
            at,
        } => {
            let key = context.with_state(|chat: &mut WtChat| {
                chat.seq += 1;
                let key = format!("{user_id}:{}:{}", number_text(*at), chat.seq);
                chat.state.add_reaction(FloatingReaction {
                    key: key.clone(),
                    user_id: user_id.clone(),
                    username: username.clone(),
                    emoji: Some(emoji.clone()),
                    gif: None,
                    count: None,
                    added_at: Some(now),
                });
                key
            });
            later(context, WT_REACTION_TTL_MS, move |state| state.expire_reaction(&key));
        }
        WtServerMessage::Gif {
            user_id,
            username,
            url,
            w,
            h,
            at,
        } => {
            let key = context.with_state(|chat: &mut WtChat| {
                chat.seq += 1;
                let key = format!("{user_id}:{}:g{}", number_text(*at), chat.seq);
                chat.state.add_reaction(FloatingReaction {
                    key: key.clone(),
                    user_id: user_id.clone(),
                    username: username.clone(),
                    emoji: None,
                    gif: Some(WtGifRef {
                        url: url.clone(),
                        w: *w,
                        h: *h,
                    }),
                    count: None,
                    added_at: None,
                });
                key
            });
            later(context, WT_GIF_TTL_MS, move |state| state.expire_reaction(&key));
        }
        WtServerMessage::Typing {
            user_id,
            username,
            typing,
        } => {
            context.with_state(|chat: &mut WtChat| chat.state.typing(user_id, username, *typing, now));
            keep_pruning(context);
        }
        _ => return false,
    }
    say(context);
    true
}

/// « X est en train d'écrire » s'éteint seul à son terme : un balayage tant qu'il y en a.
fn keep_pruning(context: &CoreContext) {
    let start = context.with_state(|chat: &mut WtChat| chat.pruning.is_none() && !chat.state.typing.is_empty());
    if !start {
        return;
    }
    let task = context.clone();
    let handle = context.timers.every(TYPING_PRUNE_MS, move || {
        let now = task.now_ms() as f64;
        let (changed, empty) = task.with_state(|chat: &mut WtChat| {
            let changed = chat.state.prune_typing(now);
            (changed, chat.state.typing.is_empty())
        });
        if empty && let Some(handle) = task.with_state(|chat: &mut WtChat| chat.pruning.take()) {
            handle.cancel();
        }
        if changed {
            say(&task);
        }
    });
    context.with_state(|chat: &mut WtChat| chat.pruning = Some(handle));
}

/// Le débit, la même règle que le serveur : refuser ici plutôt que perdre là-bas.
fn allow(context: &CoreContext, kind: WtChatRateKind, name: &'static str) -> bool {
    let now = context.now_ms() as f64;
    context.with_state(|chat: &mut WtChat| {
        let (allowed, bucket) = take_rate_token(chat.rates.get(name).copied(), kind.policy(), now);
        chat.rates.insert(name, bucket);
        allowed
    })
}

/// Un message ; `false` : rien n'est parti (vide, au-delà du débit, canal fermé).
pub fn send_text(context: &CoreContext, text: &str) -> bool {
    let trimmed: String = crate::text::js_trim(text).chars().take(WT_CHAT_MAX_LENGTH).collect();
    if trimmed.is_empty() || !allow(context, WtChatRateKind::Message, "message") {
        return false;
    }
    stop_typing(context, false);
    server::send(context, &json!({ "type": "wt:chat", "text": trimmed }))
}

/// Une réaction ; au-delà du débit elle attend son jeton (`outbox.rs`) ; `false` : file pleine ou canal fermé.
pub fn send_reaction(context: &CoreContext, emoji: &str) -> bool {
    offer(
        context,
        Held::Reaction,
        json!({ "type": "wt:reaction", "emoji": emoji }),
    )
}

pub fn send_gif(context: &CoreContext, gif: &WtGifRef) -> bool {
    offer(
        context,
        Held::Gif,
        json!({ "type": "wt:gif", "url": gif.url, "w": gif.w, "h": gif.h }),
    )
}

pub fn set_open(context: &CoreContext, open: bool) {
    let self_id = context.session.user_id();
    context.with_state(|chat: &mut WtChat| chat.state.set_open(open, self_id.as_deref()));
    say(context);
}

/// Une frappe dans le champ : `typing: true` au plus toutes les 2 s, `false` après 4 s sans frappe.
pub fn notify_typing(context: &CoreContext) {
    if !context.capabilities.server_has("watchTogether.typing") {
        return;
    }
    let now = context.now_ms() as f64;
    let due =
        context.read_state(|chat: &WtChat| !chat.typing_active || now - chat.typing_sent_at >= WT_TYPING_RESEND_MS);
    if due && server::send(context, &json!({ "type": "wt:typing", "typing": true })) {
        context.with_state(|chat: &mut WtChat| {
            chat.typing_active = true;
            chat.typing_sent_at = now;
        });
    }
    let task = context.clone();
    let idle = context
        .timers
        .after(WT_TYPING_IDLE_MS as u64, move || stop_typing(&task, true));
    if let Some(previous) = context.with_state(|chat: &mut WtChat| chat.typing_idle.replace(idle)) {
        previous.cancel();
    }
}

/// On cesse de « taper » ; `tell` : le dire au groupe (un message envoyé l'éteint déjà chez les autres).
pub fn stop_typing(context: &CoreContext, tell: bool) {
    let (active, idle) = context.with_state(|chat: &mut WtChat| {
        chat.typing_sent_at = 0.0;
        (std::mem::take(&mut chat.typing_active), chat.typing_idle.take())
    });
    if let Some(idle) = idle {
        idle.cancel();
    }
    if active && tell {
        server::send(context, &json!({ "type": "wt:typing", "typing": false }));
    }
}

/// Un nombre écrit comme JavaScript l'écrit dans un gabarit (`${at}`) : sans « .0 » s'il est entier.
fn number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}
