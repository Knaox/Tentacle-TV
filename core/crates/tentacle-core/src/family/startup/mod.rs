//! LE DÉMARRAGE, vu de la famille : l'ordre des fenêtres (`order`), le premier lancement d'un profil et
//! les deux rappels qui passent après lui (`first_run`).

mod first_run;
mod order;
mod subject;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::picker_memory::on_mobile;
use crate::context::CoreContext;
use crate::door::Refusal;

pub use first_run::{
    AvatarInvitationTurn, FIRST_RUN_SEEN_KEY, FirstRun, FirstRunFacts, FirstRunStep, HOME_SEEN_MS, first_run_steps,
};
pub use order::{StartupWindow, startup_ahead, startup_may_show, startup_queue, startup_turn};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyStartupIntent {
    /// Celles de la file qui peuvent paraître, sachant celles qui ne se sont pas tues. `page_open` : une page
    /// est ouverte par-dessus les onglets (un lien, une notification, un geste).
    StartupTurn {
        busy: Vec<StartupWindow>,
        #[serde(default)]
        page_open: bool,
    },
    /// Le premier lancement du profil de la session : ses étapes, ou aucune.
    FirstRun,
    FirstRunStepDone {
        step: FirstRunStep,
        #[serde(default)]
        skipped: bool,
    },
    /// Il l'a vu ici : il ne revient pas (« Reproposer » du serveur le rouvre).
    FirstRunDone,
    /// La galerie s'ouvre-t-elle d'elle-même ? `home_seen_ms` : depuis quand l'accueil prêt est sous les yeux.
    AvatarInvitation {
        #[ts(type = "number")]
        home_seen_ms: i64,
    },
    /// Elle vient de s'ouvrir : une fois par profil et par appareil.
    AvatarInvitationShown,
    /// « Posez votre code PIN », au démarrage.
    PinWindow,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyStartupAnswer {
    StartupTurn(Vec<StartupWindow>),
    FirstRun(FirstRun),
    FirstRunStepDone(()),
    FirstRunDone(()),
    AvatarInvitation(AvatarInvitationTurn),
    AvatarInvitationShown(()),
    PinWindow(bool),
}

pub async fn handle_startup(
    context: &CoreContext,
    intent: FamilyStartupIntent,
) -> Result<FamilyStartupAnswer, Refusal> {
    use FamilyStartupAnswer as A;
    Ok(match intent {
        FamilyStartupIntent::StartupTurn { busy, page_open } => {
            let mobile = on_mobile(context).await;
            A::StartupTurn(startup_turn(mobile, page_open, &busy))
        }
        FamilyStartupIntent::FirstRun => A::FirstRun(first_run::first_run(context).await),
        FamilyStartupIntent::FirstRunStepDone { step, skipped } => {
            first_run::step_done(context, step, skipped).await?;
            A::FirstRunStepDone(())
        }
        FamilyStartupIntent::FirstRunDone => {
            first_run::done(context).await;
            A::FirstRunDone(())
        }
        FamilyStartupIntent::AvatarInvitation { home_seen_ms } => {
            A::AvatarInvitation(first_run::avatar_invitation(context, home_seen_ms).await)
        }
        FamilyStartupIntent::AvatarInvitationShown => {
            first_run::invited(context).await;
            A::AvatarInvitationShown(())
        }
        FamilyStartupIntent::PinWindow => A::PinWindow(first_run::pin_window(context).await),
    })
}
