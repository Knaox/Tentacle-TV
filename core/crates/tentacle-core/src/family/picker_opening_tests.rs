//! « Qui regarde ? » à l'ouverture d'une session : pour quelle session, et la réponse tardive.

use super::picker_opening::{
    LAUNCH_CHECK_BUDGET_MS, OpeningQuestion, SessionOrigin, late_answer_asks, opening_question,
};

#[test]
fn a_restored_session_decides_from_the_mirror_first() {
    assert_eq!(
        opening_question(SessionOrigin::Restored, true),
        OpeningQuestion::MirrorFirst
    );
    // En direct aussi : les comptes de l'appareil se lisent sans réseau.
    assert_eq!(
        opening_question(SessionOrigin::Restored, false),
        OpeningQuestion::MirrorFirst
    );
}

#[test]
fn a_sign_in_on_a_server_asks_the_server_itself() {
    // K-17 : « à la prochaine connexion » — le miroir d'une session d'avant ne décide pas.
    assert_eq!(
        opening_question(SessionOrigin::SignedIn, true),
        OpeningQuestion::ServerOnly
    );
}

#[test]
fn a_direct_sign_in_or_a_picked_profile_is_already_a_choice() {
    assert_eq!(opening_question(SessionOrigin::SignedIn, false), OpeningQuestion::None);
    assert_eq!(
        opening_question(SessionOrigin::ProfilePicked, true),
        OpeningQuestion::None
    );
    assert_eq!(
        opening_question(SessionOrigin::ProfilePicked, false),
        OpeningQuestion::None
    );
}

#[test]
fn a_fresh_answer_covers_the_app_only_within_the_budget() {
    assert!(late_answer_asks(true, 0, false));
    assert!(late_answer_asks(true, LAUNCH_CHECK_BUDGET_MS, false));
    // Plus tard : la préférence vaudra à l'ouverture suivante (le miroir est à jour).
    assert!(!late_answer_asks(true, LAUNCH_CHECK_BUDGET_MS + 1, false));
    // Une horloge qui recule ne couvre rien.
    assert!(!late_answer_asks(true, -5, false));
}

#[test]
fn a_fresh_answer_never_asks_again_once_a_profile_was_picked() {
    assert!(!late_answer_asks(true, 200, true));
    assert!(!late_answer_asks(false, 200, false));
}
