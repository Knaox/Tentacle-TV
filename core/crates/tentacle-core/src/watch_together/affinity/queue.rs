//! La FILE de ma pile : rejoindre, recharges, votes, annulations passent en SÉRIE — une recharge
//! part toujours après les votes qui la précèdent, le serveur ne ressert donc jamais une carte dont
//! le verdict est encore en route. Un changement de séance repart de zéro (la génération).

use super::deck::{DeckAction, exclude_keys, reduce};
use super::rest;
use super::runtime::{refresh, settle};
use super::state::{AffinityRuntime, DeckOp};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Taille d'un lot, et seuil de file sous lequel on en redemande un.
const BATCH: u32 = 10;
const REFILL_AT: usize = 4;

/// Met un appel de la pile en file ; une seule boucle les passe, dans l'ordre.
pub(super) fn enqueue(context: &CoreContext, op: DeckOp) {
    let start = context.with_state(|runtime: &mut AffinityRuntime| {
        runtime.ops.push_back(op);
        !std::mem::replace(&mut runtime.draining, true)
    });
    if !start {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        loop {
            let next = task.with_state(|runtime: &mut AffinityRuntime| {
                let next = runtime.ops.pop_front();
                runtime.draining = next.is_some();
                next
            });
            let Some(op) = next else { break };
            run(&task, op).await;
        }
    });
}

fn current(context: &CoreContext, generation: u64) -> bool {
    context.read_state(|runtime: &AffinityRuntime| runtime.generation == generation)
}

/// Un appel qui a échoué : séance périmée → relire ; sinon, l'erreur de la pile.
fn fail(context: &CoreContext, generation: u64, refusal: Refusal) {
    if !current(context, generation) {
        return;
    }
    if rest::is_gone(refusal) {
        refresh(context);
    } else {
        context.with_state(|runtime: &mut AffinityRuntime| runtime.error = true);
        settle(context, Vec::new());
    }
}

fn change_deck(context: &CoreContext, generation: u64, change: impl FnOnce(&mut AffinityRuntime)) {
    let applied = context.with_state(|runtime: &mut AffinityRuntime| {
        let live = runtime.generation == generation;
        if live {
            change(runtime);
        }
        live
    });
    if applied {
        settle(context, Vec::new());
    }
}

async fn run(context: &CoreContext, op: DeckOp) {
    match op {
        DeckOp::Join { generation, session } => match rest::join(context, BATCH).await {
            Ok((joined, _)) if joined != session && current(context, generation) => refresh(context),
            Ok((_, cards)) => change_deck(context, generation, |runtime| {
                runtime.deck = reduce(&runtime.deck, &DeckAction::Loaded(cards));
            }),
            Err(refusal) => fail(context, generation, refusal),
        },
        DeckOp::Refill { generation, session } => {
            let exclude = context.read_state(|runtime: &AffinityRuntime| exclude_keys(&runtime.deck));
            let result = rest::cards(context, session, BATCH, &exclude).await;
            context.with_state(|runtime: &mut AffinityRuntime| {
                if runtime.generation == generation {
                    runtime.refilling = false;
                }
            });
            match result {
                Ok(cards) => change_deck(context, generation, |runtime| {
                    runtime.deck = reduce(&runtime.deck, &DeckAction::Loaded(cards));
                }),
                Err(refusal) => fail(context, generation, refusal),
            }
        }
        DeckOp::Vote {
            generation,
            session,
            key,
            verdict,
        } => match rest::vote(context, session, &key, verdict).await {
            Ok((true, Some(after))) if current(context, generation) => {
                // Mon verdict a fait un match : l'état qui le porte l'affiche aussitôt.
                let applied = context.with_state(|runtime: &mut AffinityRuntime| runtime.store.apply_push(Some(after)));
                if applied {
                    settle(context, Vec::new());
                }
            }
            Ok(_) => {}
            Err(refusal) if rest::is_gone(refusal) => fail(context, generation, refusal),
            Err(_) => change_deck(context, generation, |runtime| {
                runtime.deck = reduce(&runtime.deck, &DeckAction::Restore(key));
                runtime.save_failed = true;
            }),
        },
        DeckOp::Undo {
            generation,
            session,
            key,
        } => {
            if let Err(refusal) = rest::undo(context, session, &key).await
                && rest::is_gone(refusal)
            {
                fail(context, generation, refusal);
            }
        }
    }
}

/// La file baisse : un lot de plus (une seule recharge à la fois).
pub(super) fn refill_if_needed(context: &CoreContext) {
    let op = context.with_state(|runtime: &mut AffinityRuntime| {
        let session = runtime.deck_session?;
        let deck = &runtime.deck;
        if !deck.loaded || deck.exhausted || runtime.error || runtime.refilling || deck.queue.len() > REFILL_AT {
            return None;
        }
        runtime.refilling = true;
        Some(DeckOp::Refill {
            generation: runtime.generation,
            session,
        })
    });
    if let Some(op) = op {
        enqueue(context, op);
    }
}
