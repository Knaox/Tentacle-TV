//! « REGARDER ENSEMBLE » de la fiche (`useWtDetailAction.ts`) : l'action nommée
//! `watch_together::DetailAction { item_id }` que la fiche envoie (le bouton est à `parcourir`, le
//! GESTE ici). Hôte d'un groupe : « Inviter » ; un groupe du compte sur un autre appareil : cet
//! appareil s'y ajoute ; sinon le groupe se crée avec CE titre au programme, puis « Votre groupe est
//! prêt ». Un refus se dit (`alreadyInGroup`, `elsewhereJoinFailed`).
use gpui::{Action, App};
use serde::Deserialize;
use tentacle_client::WatchTogetherIntent;

use super::{SeatHandle, room};

#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = watch_together)]
pub struct DetailAction {
    pub item_id: String,
}

pub(super) fn init(cx: &mut App) {
    cx.on_action(|action: &DetailAction, cx| run(action, cx));
}

fn run(action: &DetailAction, cx: &mut App) {
    let Some(seat) = cx.try_global::<SeatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    let Some(view) = seat.read(cx).view.clone() else { return };
    if view.is_in_group {
        room::open(seat, room::View::Invite, cx);
        return;
    }
    seat.update(cx, |seat, cx| {
        if view.elsewhere.is_some() {
            seat.ask_or_say(
                WatchTogetherIntent::SessionJoinHere,
                "watchTogether:elsewhereJoinFailed",
                cx,
            );
        } else {
            let intent = WatchTogetherIntent::SessionCreate {
                item_id: Some(action.item_id.clone()),
                group_name: view.self_name.clone().unwrap_or_default(),
            };
            seat.ask_or_say(intent, "watchTogether:alreadyInGroup", cx);
        }
    });
}
