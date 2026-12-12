//! Les GESTES de l'affinité : ouvrir, choisir un type, juger, annuler, répondre au match,
//! quitter. Ce qui vaut pour le groupe part au serveur ; la vue revient par `settle`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::deck::{DeckAction, key_of, reduce};
use super::model::{AffinityKind, AffinityVerdict};
use super::queue::enqueue;
use super::rest;
use super::runtime::{schedule_notice_clear, self_id, settle};
use super::state::{AffinityRuntime, Answering, DeckOp};
use super::store::{ModalView, Said};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::detail::watch_state::{SeriesPlayTarget, series_play_target};
use crate::library::remote::detail;
use crate::library::remote::fetch::Remote;

/// Où aller après « Regarder ensemble » : le lecteur, sinon la fiche.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "WtAffinityLaunchTarget")]
pub enum LaunchTarget {
    Watch { item_id: String },
    Detail { item_id: String },
}

pub fn open(context: &CoreContext, view: Option<ModalView>) {
    context.with_state(|runtime: &mut AffinityRuntime| runtime.store.open(view));
    settle(context, Vec::new());
}

pub fn show(context: &CoreContext, view: ModalView) {
    context.with_state(|runtime: &mut AffinityRuntime| runtime.store.show_view(view));
    settle(context, Vec::new());
}

/// Fermer la modale, c'est QUITTER l'affinité (à deux, elle se referme chez l'autre aussi) ; sans
/// séance, seulement fermer.
pub fn quit(context: &CoreContext) {
    let running = context.with_state(|runtime: &mut AffinityRuntime| {
        let running = runtime.store.state.is_some();
        runtime.store.close();
        running
    });
    if running {
        let task = context.clone();
        context.tasks.spawn(async move {
            let _ = rest::leave(&task).await;
        });
    }
    settle(context, Vec::new());
}

/// MASQUER la modale sans quitter (12/12) : un clic sur une carte ouvre sa page — la séance continue
/// chez tous, et l'entrée du panneau ou de la salle rouvre la pile là où elle en était.
pub fn hide(context: &CoreContext) {
    context.with_state(|runtime: &mut AffinityRuntime| runtime.store.hide());
    settle(context, Vec::new());
}

/// Compte les titres de chaque type que tout le groupe peut lire.
pub fn count_kinds(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        let result = rest::kinds(&task).await;
        task.with_state(|runtime: &mut AffinityRuntime| match result {
            Ok(kinds) => runtime.kinds = Some(kinds),
            Err(refusal) => {
                runtime.kinds_failed = true;
                if refusal == Refusal(rest::REFUSAL_TOO_OLD) {
                    runtime.problem = Some(Said::key("affinityServerTooOld"));
                }
            }
        });
        settle(&task, Vec::new());
    });
}

/// « Réessayer » : le compte des types se refait, ou la pile se rejoint.
pub fn retry(context: &CoreContext) {
    context.with_state(|runtime: &mut AffinityRuntime| {
        if runtime.kinds_failed {
            runtime.kinds_requested = false;
            runtime.problem = None;
        }
        if runtime.error {
            runtime.error = false;
            if !runtime.deck.loaded {
                // Avant tout premier lot : on rejoint de nouveau.
                runtime.deck_session = None;
            }
        }
    });
    settle(context, Vec::new());
}

/// Lance l'affinité chez tout le groupe, la reprend, ou change de type.
pub async fn start(context: &CoreContext, kind: AffinityKind) {
    context.with_state(|runtime: &mut AffinityRuntime| {
        runtime.busy_kind = Some(kind);
        runtime.problem = None;
    });
    settle(context, Vec::new());
    let result = rest::start(context, kind).await;
    context.with_state(|runtime: &mut AffinityRuntime| {
        runtime.busy_kind = None;
        match result {
            Ok(state) => {
                runtime.store.apply_push(state);
                runtime.store.show_view(ModalView::Deck);
            }
            Err(Refusal("wt_affinity_empty_catalog")) => {
                if let Some(kinds) = runtime.kinds.as_mut() {
                    kinds.set_count(kind, 0.0);
                }
            }
            Err(Refusal("wt_affinity_need_two")) => runtime.problem = Some(Said::key("affinityNeedTwo")),
            Err(_) => runtime.problem = Some(Said::key("errorGeneric")),
        }
    });
    settle(context, Vec::new());
}

/// Un verdict sur la carte du dessus.
pub fn judge(context: &CoreContext, verdict: AffinityVerdict) {
    let op = context.with_state(|runtime: &mut AffinityRuntime| {
        let session = runtime.deck_session?;
        let key = key_of(runtime.top()?).to_owned();
        runtime.deck = reduce(&runtime.deck, &DeckAction::Judged(verdict));
        Some(DeckOp::Vote {
            generation: runtime.generation,
            session,
            key,
            verdict,
        })
    });
    if let Some(op) = op {
        enqueue(context, op);
    }
    settle(context, Vec::new());
}

/// Annule le dernier geste : la carte revient en haut, le serveur l'oublie.
pub fn undo(context: &CoreContext) {
    let op = context.with_state(|runtime: &mut AffinityRuntime| {
        let session = runtime.deck_session?;
        let key = key_of(&runtime.deck.history.last()?.card).to_owned();
        runtime.deck = reduce(&runtime.deck, &DeckAction::Undone);
        Some(DeckOp::Undo {
            generation: runtime.generation,
            session,
            key,
        })
    });
    if let Some(op) = op {
        enqueue(context, op);
    }
    settle(context, Vec::new());
}

pub fn dismiss_save_failed(context: &CoreContext) {
    context.with_state(|runtime: &mut AffinityRuntime| runtime.save_failed = false);
    settle(context, Vec::new());
}

pub fn dismiss_pill(context: &CoreContext) {
    context.with_state(|runtime: &mut AffinityRuntime| {
        if let Some(session) = runtime.store.state.as_ref().map(|state| state.session_id) {
            runtime.store.dismiss_pill(session);
        }
    });
    settle(context, Vec::new());
}

pub fn set_watching(context: &CoreContext, watching: bool) {
    let changed = context
        .with_state(|runtime: &mut AffinityRuntime| std::mem::replace(&mut runtime.watching, watching) != watching);
    if changed {
        settle(context, Vec::new());
    }
}

/// Une réponse que le serveur n'a pas prise ; `answered` : un autre a répondu avant (l'état dit la suite).
fn answer_failed(context: &CoreContext, refusal: Refusal) {
    let notice = context.with_state(|runtime: &mut AffinityRuntime| {
        runtime.answering = None;
        (refusal.0 != "wt_affinity_answered").then(|| runtime.store.show_notice(None, Said::key("errorGeneric")))
    });
    if let Some(id) = notice {
        schedule_notice_clear(context, id);
    }
    settle(context, Vec::new());
}

/// « Continuer à swiper » : le match est écarté chez tous.
pub async fn dismiss_match(context: &CoreContext) {
    let Some(key) = proposal_key(context) else { return };
    context.with_state(|runtime: &mut AffinityRuntime| runtime.answering = Some(Answering::Continue));
    settle(context, Vec::new());
    match rest::dismiss(context, &key).await {
        Ok(state) => {
            context.with_state(|runtime: &mut AffinityRuntime| {
                runtime.answering = None;
                runtime.store.apply_push(state);
            });
            settle(context, Vec::new());
        }
        Err(refusal) => answer_failed(context, refusal),
    }
}

fn proposal_key(context: &CoreContext) -> Option<String> {
    let id = self_id(context);
    context.read_state(|runtime: &AffinityRuntime| {
        let state = runtime
            .store
            .state
            .as_ref()
            .filter(|state| state.has_participant(&id))?;
        state.proposals.first().map(|proposal| proposal.key.clone())
    })
}

/// « Regarder ensemble » : le serveur d'abord (il referme la séance chez tous), puis où aller — une
/// série se lit à l'épisode à reprendre de celui qui lance ; terminée, sa fiche.
pub async fn launch(context: &CoreContext) -> Result<Option<LaunchTarget>, Refusal> {
    let id = self_id(context);
    let Some(matched) = context.read_state(|runtime: &AffinityRuntime| {
        let state = runtime
            .store
            .state
            .as_ref()
            .filter(|state| state.has_participant(&id))?;
        state.proposals.first().cloned()
    }) else {
        return Ok(None);
    };
    context.with_state(|runtime: &mut AffinityRuntime| runtime.answering = Some(Answering::Watch));
    settle(context, Vec::new());
    if let Err(refusal) = rest::launch(context, &matched.key).await {
        answer_failed(context, refusal);
        return Err(refusal);
    }
    let target = if matched.media_type == "tv" {
        let next = match Remote::open(context) {
            Ok(remote) => detail::series_watch_state(&remote, &matched.item_id).await.ok(),
            Err(_) => None,
        };
        match series_play_target(next.as_ref()) {
            SeriesPlayTarget::Episode { episode_id } => LaunchTarget::Watch { item_id: episode_id },
            _ => LaunchTarget::Detail {
                item_id: matched.item_id.clone(),
            },
        }
    } else {
        LaunchTarget::Watch {
            item_id: matched.item_id.clone(),
        }
    };
    context.with_state(|runtime: &mut AffinityRuntime| {
        runtime.answering = None;
        runtime.store.close();
    });
    settle(context, Vec::new());
    Ok(Some(target))
}

/// Un lancement de groupe arrive (`wt:state`) : m'emmène-t-il comme un premier lancement ?
pub fn follows_launch(context: &CoreContext) -> bool {
    let now = context.now_ms();
    context.with_state(|runtime: &mut AffinityRuntime| runtime.store.consume_launch_follow(now))
}
