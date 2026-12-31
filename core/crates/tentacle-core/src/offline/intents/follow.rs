//! Sur la porte : le SUIVI d'un lot hors de l'app (`runtime/follow.rs`) — les mots et les réglages que l'app donne une
//! fois, et ce que le système a fait de chaque dessin.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::offline::runtime::follow::{self, OfflineFollowSetup, OfflineLiveFate};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OfflineFollowIntent {
    /// Ce que l'app donne une fois, AVANT d'ouvrir le hors ligne ; de nouveau quand la langue ou un réglage change.
    FollowTransfers { setup: Box<OfflineFollowSetup> },
    /// Le natif : ce que le système a fait du dessin `drawing` (`offline/live`).
    LiveFate { drawing: i64, fate: OfflineLiveFate },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineFollowAnswer {
    FollowTransfers(()),
    LiveFate(()),
}

pub fn handle(context: &CoreContext, intent: OfflineFollowIntent) -> OfflineFollowAnswer {
    match intent {
        OfflineFollowIntent::FollowTransfers { setup } => {
            follow::set_up(context, *setup);
            OfflineFollowAnswer::FollowTransfers(())
        }
        OfflineFollowIntent::LiveFate { drawing, fate } => {
            follow::told_fate(context, drawing, fate);
            OfflineFollowAnswer::LiveFate(())
        }
    }
}
