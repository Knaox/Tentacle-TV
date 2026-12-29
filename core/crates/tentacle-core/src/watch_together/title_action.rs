//! « REGARDER ENSEMBLE » DEPUIS UN TITRE : hors groupe, ouvrir la salle avec lui au programme ; dans un groupe, inviter, si on le
//! peut ; un groupe du compte en cours sur un AUTRE appareil se rejoint ici, jamais un second. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::server::view::SessionView;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WtTitleAction {
    Invite,
    JoinHere,
    Create,
}

/// `None` : aucun bouton (un membre qui ne peut pas inviter, un compte « rejoindre seulement »).
pub fn title_action(may_create: bool, in_group: bool, may_invite: bool, elsewhere: bool) -> Option<WtTitleAction> {
    match (may_create, in_group) {
        (false, _) => None,
        (true, true) => may_invite.then_some(WtTitleAction::Invite),
        (true, false) if elsewhere => Some(WtTitleAction::JoinHere),
        (true, false) => Some(WtTitleAction::Create),
    }
}

impl SessionView {
    pub(super) fn with_title_action(mut self) -> Self {
        self.title_action = title_action(
            self.may_create,
            self.is_in_group,
            self.may_invite,
            self.elsewhere.is_some(),
        );
        self
    }
}

/// Une collection ne se regarde pas : on choisit un de ses titres.
pub fn is_watchable(kind: &str) -> bool {
    kind != "BoxSet"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_is_never_opened_twice_and_only_who_may_invites() {
        use WtTitleAction::{Create, Invite, JoinHere};
        assert_eq!(title_action(true, false, false, false), Some(Create));
        assert_eq!(title_action(true, false, false, true), Some(JoinHere));
        assert_eq!(title_action(true, true, true, false), Some(Invite));
        assert_eq!(title_action(true, true, false, false), None, "un membre ordinaire");
        assert_eq!(title_action(false, false, false, true), None, "rejoindre seulement");
    }
}
