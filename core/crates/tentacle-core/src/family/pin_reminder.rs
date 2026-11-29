//! « Action recommandée : posez votre code PIN » — QUI la voit, et où.
//! Pendant de `familyPinReminder.ts`. Le rappel vaut pour le propriétaire
//! comme pour un membre, depuis une session PERSONNELLE, jamais pour un
//! invité ni pour le compte de démonstration.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::rules::same_user_id;

/// Le rappel masquable du code PIN (`help/dismissibleHints.ts`).
pub const FAMILY_PIN_HINT: &str = "familyPin";

/// Ce que la règle lit du compte dans `GET /api/family`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinReminderAccount {
    pub personal_session: bool,
    pub review_account: bool,
    pub has_pin: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PinReminderProfile {
    pub user_id: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinReminderFamily {
    pub profiles: Vec<PinReminderProfile>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinReminderOverview {
    pub account: PinReminderAccount,
    /// Rien : ce compte n'a pas de famille.
    pub family: Option<PinReminderFamily>,
}

/// Ce que l'on lit des rappels du compte.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinReminderHints {
    pub dismissed: Vec<String>,
    pub known: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPinReminderInput {
    /// `GET /api/family` ; absent tant qu'il n'a pas répondu, ou sans Famille.
    #[serde(default)]
    #[ts(optional)]
    pub overview: Option<PinReminderOverview>,
    /// Les rappels masqués du compte ; absents tant qu'ils ne sont pas connus.
    #[serde(default)]
    #[ts(optional)]
    pub hints: Option<PinReminderHints>,
    /// Le compte de la session, s'il est connu.
    #[serde(default)]
    #[ts(optional)]
    pub user_id: Option<String>,
}

/// `card` : la carte permanente de Réglages › Famille ; `startup` : la fenêtre
/// « Action recommandée » au démarrage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyPinReminder {
    pub card: bool,
    pub startup: bool,
}

pub fn family_pin_reminder(input: &FamilyPinReminderInput) -> FamilyPinReminder {
    let Some(overview) = input.overview.as_ref() else {
        return FamilyPinReminder::default();
    };
    let Some(family) = overview.family.as_ref() else {
        return FamilyPinReminder::default();
    };
    let account = overview.account;
    if !account.personal_session || account.review_account || account.has_pin {
        return FamilyPinReminder::default();
    }
    // Un invité n'ouvre jamais de session personnelle — garde de plus, si le
    // compte se reconnaît parmi les profils de la famille.
    let user_id = input.user_id.as_deref().filter(|user_id| !user_id.is_empty());
    let guest = |user_id: &str| {
        family
            .profiles
            .iter()
            .any(|profile| profile.kind == "guest" && same_user_id(&profile.user_id, user_id))
    };
    if user_id.is_some_and(guest) {
        return FamilyPinReminder::default();
    }
    let has = |list: &[String]| list.iter().any(|hint| hint == FAMILY_PIN_HINT);
    FamilyPinReminder {
        card: true,
        // Rien tant que les rappels du compte ne sont pas connus.
        startup: input
            .hints
            .as_ref()
            .is_some_and(|hints| has(&hints.known) && !has(&hints.dismissed)),
    }
}
