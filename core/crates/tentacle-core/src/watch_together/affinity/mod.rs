//! L'AFFINITÉ de Watch Together — le swipe de groupe (« Trouver quoi regarder »), portée de
//! `packages/api-client/src/watchTogether/affinity*` et `useAffinityDeck`. Un mode PARTAGÉ : la
//! lancer l'ouvre chez tout le groupe, un match s'affiche chez tous en même temps, la première
//! réponse vaut pour tous ; sous deux membres, elle se referme. Avec un serveur Tentacle
//! seulement : SyncPlay de Jellyfin n'en a pas (`watchTogether.affinity`).
//!
//! Les gestes montent en REST (`rest`) ; l'état redescend par le canal du serveur
//! (`wt:affinity`, `runtime::on_message`). L'écran ne lit que la vue (`view::AffinityView`).

mod actions;
pub mod deck;
mod events;
#[cfg(test)]
mod events_tests;
pub mod model;
mod queue;
mod rest;
mod runtime;
mod state;
pub mod store;
pub mod view;

pub use actions::LaunchTarget;
pub use actions::follows_launch;
pub use runtime::{on_message, on_room, refresh};
pub use state::Answering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{WatchTogetherAnswer, WatchTogetherIntent};
use crate::context::CoreContext;
use crate::door::Refusal;
use model::{AffinityKind, AffinityVerdict};
use store::ModalView;

/// Les gestes de l'affinité : sa vue ; ouvrir la modale (sur la vue qui convient, ou celle-ci) ;
/// changer de vue ; la quitter (fermer, c'est quitter) ; la masquer sans quitter (ouvrir la page
/// d'une carte) ; lancer un type ; juger, annuler ; réessayer ; masquer « non enregistré », la
/// pilule ; dire si l'appareil regarde ; répondre au match.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "WtAffinityIntent")]
pub enum AffinityIntent {
    View,
    Open {
        #[serde(default)]
        #[ts(optional)]
        view: Option<ModalView>,
    },
    Show {
        view: ModalView,
    },
    Quit,
    Hide,
    Start {
        kind: AffinityKind,
    },
    Judge {
        verdict: AffinityVerdict,
    },
    Undo,
    Retry,
    SaveFailedDismiss,
    PillDismiss,
    Watching {
        watching: bool,
    },
    DismissMatch,
    Launch,
}

/// Ce que l'affinité répond : sa vue, ou où aller après « Regarder ensemble » (`null` : plus de match).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "WtAffinityAnswer")]
pub enum AffinityAnswer {
    View(Box<view::AffinityView>),
    Launch(Option<LaunchTarget>),
}

fn view(context: &CoreContext) -> AffinityAnswer {
    AffinityAnswer::View(Box::new(runtime::view(context)))
}

async fn answer(context: &CoreContext, intent: AffinityIntent) -> Result<AffinityAnswer, Refusal> {
    use AffinityIntent as I;
    match intent {
        I::View => {}
        I::Open { view } => actions::open(context, view),
        I::Show { view } => actions::show(context, view),
        I::Quit => actions::quit(context),
        I::Hide => actions::hide(context),
        I::Start { kind } => actions::start(context, kind).await,
        I::Judge { verdict } => actions::judge(context, verdict),
        I::Undo => actions::undo(context),
        I::Retry => actions::retry(context),
        I::SaveFailedDismiss => actions::dismiss_save_failed(context),
        I::PillDismiss => actions::dismiss_pill(context),
        I::Watching { watching } => actions::set_watching(context, watching),
        I::DismissMatch => actions::dismiss_match(context).await,
        I::Launch => return actions::launch(context).await.map(AffinityAnswer::Launch),
    }
    Ok(view(context))
}

/// Rend la réponse d'un geste de l'affinité ; `Err(intention)` : elle n'est pas à l'affinité.
pub async fn handle(
    context: &CoreContext,
    intent: WatchTogetherIntent,
) -> Result<Result<WatchTogetherAnswer, Refusal>, WatchTogetherIntent> {
    match intent {
        WatchTogetherIntent::Affinity { intent } => Ok(answer(context, intent)
            .await
            .map(|answer| WatchTogetherAnswer::Affinity(Box::new(answer)))),
        other => Err(other),
    }
}
