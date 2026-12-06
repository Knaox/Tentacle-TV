//! La FILE des réactions et des GIF au-delà du débit (06/12, demande de Damien : « on doit pouvoir
//! spam les emojis ou gif sans être déconnecté »).
//!
//! Avant, un geste au-delà du seau à jetons (`chat_rate.rs`, la règle du serveur) était PERDU, et
//! l'écran disait « Doucement ». Désormais le moteur le RETIENT et l'envoie dès qu'un jeton revient,
//! dans l'ordre des clics — le serveur, qui tient la même règle, ne l'ignore donc jamais. La file est
//! bornée (au-delà, le geste est refusé comme avant) ; l'écran dit sobrement combien attendent.
//! Les messages texte n'y passent pas : un message retenu arriverait hors de sa conversation.

use std::collections::VecDeque;

use serde_json::Value;

use super::super::chat_rate::{WtChatRateKind, WtRateBucket, WtRatePolicy, take_rate_token};
use super::super::js_num::js_min;
use super::super::server::runtime as server;
use super::runtime::{WtChat, say};
use crate::context::CoreContext;

/// Ce que la file garde au plus : deux secondes de réactions au rythme soutenu, dix GIF.
pub const REACTION_HOLD_MAX: usize = 20;
pub const GIF_HOLD_MAX: usize = 10;
/// Une marge sur l'instant où le jeton revient : le serveur reçoit après nous, jamais avant, mais
/// deux envois peuvent s'y tasser en route.
pub const DRAIN_MARGIN_MS: f64 = 30.0;

/// Ce que devient un geste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Un jeton : il part.
    Now,
    /// Retenu, il partira au retour d'un jeton.
    Held,
    /// La file est pleine : refusé, comme avant.
    Refused,
}

/// La règle : un geste part s'il a un jeton ET que personne n'attend devant lui (l'ordre des clics) ;
/// sinon il attend, tant que la file a de la place. Rend aussi le seau à garder.
pub fn fate(
    bucket: Option<WtRateBucket>,
    policy: WtRatePolicy,
    waiting: usize,
    max: usize,
    now: f64,
) -> (Fate, Option<WtRateBucket>) {
    if waiting == 0 {
        let (allowed, next) = take_rate_token(bucket, policy, now);
        let fate = if allowed {
            Fate::Now
        } else if max > 0 {
            Fate::Held
        } else {
            Fate::Refused
        };
        return (fate, Some(next));
    }
    (if waiting < max { Fate::Held } else { Fate::Refused }, bucket)
}

/// Dans combien de millisecondes le seau rendra un jeton (marge comprise).
pub fn wait_for_token(bucket: Option<WtRateBucket>, policy: WtRatePolicy, now: f64) -> f64 {
    let Some(bucket) = bucket else { return 0.0 };
    let tokens = js_min(
        policy.capacity,
        bucket.tokens + (now - bucket.at).max(0.0) / 1000.0 * policy.per_second,
    );
    if tokens >= 1.0 {
        return 0.0;
    }
    ((1.0 - tokens) / policy.per_second * 1000.0).ceil() + DRAIN_MARGIN_MS
}

/// Les deux sortes que la file retient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Reaction,
    Gif,
}

impl Held {
    pub fn kind(self) -> WtChatRateKind {
        match self {
            Self::Reaction => WtChatRateKind::Reaction,
            Self::Gif => WtChatRateKind::Gif,
        }
    }

    /// Le nom de son seau (`WtChat::rates`), le même que l'envoi immédiat.
    pub fn bucket(self) -> &'static str {
        match self {
            Self::Reaction => "reaction",
            Self::Gif => "gif",
        }
    }

    pub fn max(self) -> usize {
        match self {
            Self::Reaction => REACTION_HOLD_MAX,
            Self::Gif => GIF_HOLD_MAX,
        }
    }
}

/// Les messages retenus, prêts à partir tels quels, par sorte.
#[derive(Default)]
pub struct Outbox {
    pub reactions: VecDeque<Value>,
    pub gifs: VecDeque<Value>,
}

impl Outbox {
    pub fn queue(&mut self, held: Held) -> &mut VecDeque<Value> {
        match held {
            Held::Reaction => &mut self.reactions,
            Held::Gif => &mut self.gifs,
        }
    }

    pub fn queue_ref(&self, held: Held) -> &VecDeque<Value> {
        match held {
            Held::Reaction => &self.reactions,
            Held::Gif => &self.gifs,
        }
    }

    pub fn len(&self) -> usize {
        self.reactions.len() + self.gifs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        self.reactions.clear();
        self.gifs.clear();
    }
}

/// Un geste : il part, il attend son jeton, ou il est refusé (file pleine). `false` : refusé, ou le
/// canal est fermé.
pub fn offer(context: &CoreContext, held: Held, message: Value) -> bool {
    let now = context.now_ms() as f64;
    let fate = context.with_state(|chat: &mut WtChat| {
        let queue_len = chat.outbox.queue(held).len();
        let (fate, bucket) = fate(
            chat.rates.get(held.bucket()).copied(),
            held.kind().policy(),
            queue_len,
            held.max(),
            now,
        );
        if let Some(bucket) = bucket {
            chat.rates.insert(held.bucket(), bucket);
        }
        if fate == Fate::Held {
            chat.outbox.queue(held).push_back(message.clone());
        }
        fate
    });
    match fate {
        Fate::Now => server::send(context, &message),
        Fate::Held => {
            schedule_drain(context, held);
            say(context);
            true
        }
        Fate::Refused => false,
    }
}

fn slot(held: Held) -> usize {
    match held {
        Held::Reaction => 0,
        Held::Gif => 1,
    }
}

/// Un réveil au retour du prochain jeton (un seul par sorte).
fn schedule_drain(context: &CoreContext, held: Held) {
    let now = context.now_ms() as f64;
    let wait = context.with_state(|chat: &mut WtChat| {
        if chat.draining[slot(held)].is_some() {
            return None;
        }
        Some(wait_for_token(
            chat.rates.get(held.bucket()).copied(),
            held.kind().policy(),
            now,
        ))
    });
    let Some(wait) = wait else { return };
    let task = context.clone();
    let handle = context.timers.after(wait.max(1.0) as u64, move || drain(&task, held));
    context.with_state(|chat: &mut WtChat| chat.draining[slot(held)] = Some(handle));
}

/// Fait partir ce que le seau permet, dans l'ordre ; se réarme s'il reste du monde.
fn drain(context: &CoreContext, held: Held) {
    let now = context.now_ms() as f64;
    let ready = context.with_state(|chat: &mut WtChat| {
        chat.draining[slot(held)] = None;
        let mut ready = Vec::new();
        while !chat.outbox.queue(held).is_empty() {
            let (allowed, bucket) = take_rate_token(chat.rates.get(held.bucket()).copied(), held.kind().policy(), now);
            chat.rates.insert(held.bucket(), bucket);
            if !allowed {
                break;
            }
            ready.extend(chat.outbox.queue(held).pop_front());
        }
        ready
    });
    // Canal fermé entre-temps : le geste est perdu, comme tout envoi sur un canal fermé.
    for message in &ready {
        server::send(context, message);
    }
    if context.read_state(|chat: &WtChat| !chat.outbox.queue_ref(held).is_empty()) {
        schedule_drain(context, held);
    }
    say(context);
}

#[cfg(test)]
#[path = "outbox_tests.rs"]
mod tests;
