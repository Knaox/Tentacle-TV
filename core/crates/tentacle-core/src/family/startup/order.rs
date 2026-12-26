//! L'ORDRE DES FENÊTRES DU DÉMARRAGE. Chacune dit où elle en est ; une seule règle dit laquelle peut
//! paraître. Certaines passent dès qu'elles ont à dire (un message, une migration, « Qui regarde ? ») ;
//! les autres attendent leur tour, jamais deux l'une sur l'autre. La file dépend de l'appareil : le
//! bureau a ses nouveautés et pas de premier lancement, le mobile l'inverse.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Une fenêtre du démarrage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StartupWindow {
    /// Les avertissements du serveur et les messages brefs.
    Notices,
    /// L'affiche d'invitation de la Famille.
    Family,
    /// « Qui regarde ? » à l'ouverture.
    Profiles,
    /// Les messages de l'administrateur à cet appareil.
    Messages,
    /// L'attente d'une migration de la base du serveur.
    Migration,
    /// La page « accès suspendu ».
    Access,
    /// Le message du passage hors ligne.
    Connectivity,
    /// Une demande de permission du système.
    Permission,
    /// Les nouveautés de la version.
    WhatsNew,
    /// Le premier lancement d'un profil sur cet appareil.
    FirstRun,
    /// L'invitation à choisir un personnage.
    Avatars,
    /// « Posez votre code PIN ».
    FamilyPin,
}

use StartupWindow::{Avatars, Family, FamilyPin, FirstRun, WhatsNew};

const MOBILE: &[StartupWindow] = &[FirstRun, Avatars, FamilyPin];
const DESKTOP: &[StartupWindow] = &[FamilyPin, Family, WhatsNew, Avatars];

/// La file de cet appareil : une fenêtre qui n'y est pas n'attend personne, et toutes l'attendent.
pub fn startup_queue(mobile: bool) -> &'static [StartupWindow] {
    if mobile { MOBILE } else { DESKTOP }
}

/// `me` peut-elle paraître, sachant celles qui ne se sont pas encore tues (`busy`) ?
pub fn startup_may_show(mobile: bool, me: StartupWindow, busy: &[StartupWindow]) -> bool {
    let queue = startup_queue(mobile);
    let rank = |window: StartupWindow| queue.iter().position(|known| *known == window);
    let Some(mine) = rank(me) else { return true };
    busy.iter()
        .all(|other| *other == me || rank(*other).is_some_and(|other| other > mine))
}

/// Celles qui peuvent paraître maintenant. Une page demandée (un code scanné, une notification) passe
/// d'abord : aucune ne la recouvre, elles attendent le retour aux onglets.
pub fn startup_turn(mobile: bool, page_open: bool, busy: &[StartupWindow]) -> Vec<StartupWindow> {
    if page_open {
        return Vec::new();
    }
    let may = |window: &&StartupWindow| startup_may_show(mobile, **window, busy);
    startup_queue(mobile).iter().filter(may).copied().collect()
}

/// La fenêtre de la file qui passe avant `me` et n'a pas encore tranché : à relancer d'abord.
pub fn startup_ahead(mobile: bool, me: StartupWindow, busy: &[StartupWindow]) -> Option<StartupWindow> {
    let queue = startup_queue(mobile);
    queue
        .iter()
        .take_while(|window| **window != me)
        .find(|window| busy.contains(window))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::StartupWindow::*;
    use super::*;

    #[test]
    fn on_a_phone_the_first_run_goes_first_then_the_photo_then_the_code() {
        assert!(startup_may_show(true, FirstRun, &[Avatars, FamilyPin]));
        assert!(!startup_may_show(true, Avatars, &[FirstRun]));
        assert!(!startup_may_show(true, FamilyPin, &[Avatars]));
        // « Qui regarde ? », un message : tout le monde les attend, eux n'attendent personne.
        assert!(!startup_may_show(true, FirstRun, &[Profiles]));
        assert!(startup_may_show(true, Messages, &[Profiles, FirstRun]));
        assert!(startup_may_show(true, FamilyPin, &[]));
    }

    #[test]
    fn a_page_someone_asked_for_is_never_covered() {
        assert_eq!(startup_turn(true, false, &[FirstRun]), [FirstRun]);
        assert!(startup_turn(true, true, &[FirstRun]).is_empty());
    }

    #[test]
    fn on_a_computer_the_code_goes_before_the_invitation_then_the_news() {
        assert_eq!(startup_ahead(false, WhatsNew, &[Family, FamilyPin]), Some(FamilyPin));
        assert_eq!(startup_ahead(false, WhatsNew, &[Family]), Some(Family));
        assert_eq!(startup_ahead(false, FamilyPin, &[Family, WhatsNew]), None);
        assert!(!startup_may_show(false, Avatars, &[WhatsNew]));
    }
}
