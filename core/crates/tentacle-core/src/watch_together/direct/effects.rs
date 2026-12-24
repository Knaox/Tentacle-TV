//! Ce qu'un nouvel état de salle EN DIRECT change à l'écran — la règle du
//! canal Tentacle (`room_state::state_effects`), appliquée ici pour que les
//! clients n'aient rien à décider : les messages à dire, et le titre à suivre.
//!
//! SyncPlay ne dit pas QUI a mis en pause, repris, sauté ou lancé un titre :
//! hors de mes propres gestes, ces messages-là n'auraient personne à nommer —
//! ils se taisent (un client Jellyfin ordinaire n'en dit rien non plus).

use super::super::model::WtRoomState;
use super::super::room_state::{WtStateEffects, state_effects};

/// Les messages qui nomment l'auteur d'un geste de lecture.
const AUTHORED: &[&str] = &["pausedBy", "resumedBy", "seekedBy", "itemStartedBy"];

/// Les effets d'un état reçu ; `own` : l'écho d'un geste de cet appareil.
pub fn direct_effects(
    prev: Option<&WtRoomState>,
    next: &WtRoomState,
    cause: &str,
    own: bool,
    self_id: &str,
) -> WtStateEffects {
    let origin = own.then_some(self_id);
    let mut effects = state_effects(prev, next, cause, origin, self_id);
    // Un titre lancé emmène TOUT le groupe, pas seulement le premier : SyncPlay ne dit pas qui regarde,
    // et un membre sorti du film d'avant ne voyait jamais partir le suivant (24/12). C'est ce que fait
    // l'interface web de Jellyfin ; avec le serveur Tentacle, qui sait qui regarde, la règle reste la sienne.
    if let Some(follow) = effects.follow.as_mut() {
        follow.first_launch = true;
    }
    if origin.is_none() {
        effects.toasts.retain(|toast| !AUTHORED.contains(&toast.key));
    }
    effects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch_together::model::WtMember;

    fn room(item: Option<&str>, members: &[&str]) -> WtRoomState {
        WtRoomState {
            group_id: "g1".to_owned(),
            item_id: item.map(str::to_owned),
            members: members
                .iter()
                .map(|name| WtMember {
                    user_id: (*name).to_owned(),
                    username: (*name).to_owned(),
                    ..WtMember::default()
                })
                .collect(),
            ..WtRoomState::default()
        }
    }

    #[test]
    fn a_title_launched_by_someone_else_is_followed_without_naming_anyone() {
        let before = room(None, &["moi", "Knaoxtest2"]);
        let after = room(Some("film"), &["moi", "Knaoxtest2"]);
        let effects = direct_effects(Some(&before), &after, "setItem", false, "moi");
        let follow = effects.follow.expect("le titre se suit");
        assert_eq!(follow.item_id, "film");
        assert!(follow.first_launch);
        assert!(effects.toasts.iter().all(|toast| toast.key != "itemStartedBy"));
    }

    #[test]
    fn arrivals_and_departures_are_still_said() {
        let before = room(Some("film"), &["moi"]);
        let after = room(Some("film"), &["moi", "Knaoxtest2"]);
        let effects = direct_effects(Some(&before), &after, "presence", false, "moi");
        assert_eq!(effects.toasts.len(), 1);
        assert_eq!(effects.toasts[0].key, "memberJoined");
        assert!(effects.follow.is_none());
    }
}
