//! Ce que l'app dit à la soirée autour du film.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Held, PlaceNow, lists, place, tell};
use crate::context::CoreContext;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "WtAroundIntent")]
pub enum AroundIntent {
    /// Où en est l'app : à chaque changement.
    AroundPlace {
        place: PlaceNow,
    },
    /// Le message a été lu, ou poussé.
    AroundNoteDismiss,
    /// « Votre groupe est sur un autre appareil » : ne plus le dire de ce groupe.
    AroundElsewhereHide,
    /// En direct, les groupes de Jellyfin : relus tant qu'on les regarde (évènement `lobby`).
    LobbyFollow,
    LobbyLeave,
    /// Les gens à inviter qui répondent à `query`, relus tant que la feuille est ouverte (évènement `candidates`).
    CandidatesFollow {
        query: String,
    },
    CandidatesLeave,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "WtAroundAnswer")]
pub enum AroundAnswer {
    AroundPlace(()),
    AroundNoteDismiss(()),
    AroundElsewhereHide(()),
    LobbyFollow(()),
    LobbyLeave(()),
    CandidatesFollow(()),
    CandidatesLeave(()),
}

pub fn handle(context: &CoreContext, intent: AroundIntent) -> AroundAnswer {
    use AroundAnswer as A;
    match intent {
        AroundIntent::AroundPlace { place: now } => {
            place(context, now);
            A::AroundPlace(())
        }
        AroundIntent::AroundNoteDismiss => {
            context.with_state(|held: &mut Held| held.pile.clear());
            tell(context, Vec::new());
            A::AroundNoteDismiss(())
        }
        AroundIntent::AroundElsewhereHide => {
            context.with_state(|held: &mut Held| {
                let elsewhere = held.session.as_ref().and_then(|session| session.elsewhere.as_ref());
                held.hidden = elsewhere.map(|elsewhere| elsewhere.group_id.clone());
            });
            tell(context, Vec::new());
            A::AroundElsewhereHide(())
        }
        AroundIntent::LobbyFollow => {
            lists::follow_lobby(context);
            A::LobbyFollow(())
        }
        AroundIntent::LobbyLeave => {
            lists::leave_lobby(context);
            A::LobbyLeave(())
        }
        AroundIntent::CandidatesFollow { query } => {
            lists::follow_candidates(context, query);
            A::CandidatesFollow(())
        }
        AroundIntent::CandidatesLeave => {
            lists::leave_candidates(context);
            A::CandidatesLeave(())
        }
    }
}
