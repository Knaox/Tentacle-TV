//! Le code PIN LOCAL, prouvé par scénarios : cinq essais, blocages
//! croissants, code actuel exigé pour en changer — sur l'appareil.

use super::tests::{MINUTE, NOW, TestHasher, reference, two_accounts, with_pin};
use super::*;
use crate::family::pin_entry::{PinPhase, pin_entry_start, pin_refused};
use crate::family::profile_refusal::ProfileRefusal;

#[test]
fn the_local_pin_counts_five_tries_then_locks_this_device() {
    let mut accounts = with_pin(two_accounts(), "aaaa1111", "1234");
    let tom = reference("aaaa1111");
    // Sans code : demandé. Mal formé : refusé, sans coûter un essai.
    let asked = open_account(accounts.clone(), &tom, None, false, true, &TestHasher, NOW);
    assert_eq!(asked.outcome, Err(ProfileRefusal::PinRequired));
    let malformed = open_account(accounts.clone(), &tom, Some("12a4"), false, true, &TestHasher, NOW);
    assert_eq!(
        malformed.outcome,
        Err(ProfileRefusal::Failed {
            code: Some("family.pin_format".to_owned())
        })
    );
    assert_eq!(malformed.accounts, accounts);
    // Quatre codes faux : 4, 3, 2, 1 essais restants — le pavé de la Famille les lit tels quels.
    for left in [4.0, 3.0, 2.0, 1.0] {
        let wrong = open_account(accounts, &tom, Some("0000"), false, true, &TestHasher, NOW);
        assert_eq!(wrong.outcome, Err(ProfileRefusal::PinInvalid { attempts_left: left }));
        let pad = pin_refused(&pin_entry_start(), wrong.outcome.as_ref().unwrap_err());
        assert_eq!((pad.phase, pad.attempts_left), (PinPhase::Wrong, Some(left)));
        accounts = wrong.accounts;
    }
    // Le cinquième bloque le compte SUR CET APPAREIL, un quart d'heure.
    let locked = open_account(accounts, &tom, Some("0000"), false, true, &TestHasher, NOW);
    let until = Some("2026-11-12T15:15:00.000Z".to_owned());
    assert_eq!(locked.outcome, Err(ProfileRefusal::Locked { until: until.clone() }));
    assert_eq!(direct_picker(&locked.accounts, NOW).profiles[0].locked_until, until);
    // Bloqué : même le bon code est refusé, et l'autre compte s'ouvre toujours.
    let still = open_account(
        locked.accounts.clone(),
        &tom,
        Some("1234"),
        false,
        true,
        &TestHasher,
        NOW + MINUTE,
    );
    assert_eq!(still.outcome, Err(ProfileRefusal::Locked { until }));
    assert!(
        open_account(
            locked.accounts.clone(),
            &reference("bbbb2222"),
            None,
            false,
            true,
            &TestHasher,
            NOW
        )
        .outcome
        .is_ok()
    );
    // Le blocage échu : le bon code ouvre, et les essais ratés s'effacent.
    let opened = open_account(
        locked.accounts,
        &tom,
        Some("1234"),
        false,
        true,
        &TestHasher,
        NOW + 15 * MINUTE,
    );
    assert!(opened.outcome.is_ok());
    assert_eq!(
        opened
            .accounts
            .find(&tom)
            .and_then(|account| account.pin.as_ref())
            .and_then(|pin| pin.attempts),
        None
    );
}

#[test]
fn changing_a_pin_asks_the_current_one_with_the_same_counter() {
    let accounts = with_pin(two_accounts(), "aaaa1111", "1234");
    let tom = reference("aaaa1111");
    // Un nouveau code mal formé est refusé AVANT tout essai du code actuel.
    let malformed = set_local_pin(accounts.clone(), &tom, Some("12"), Some("0000"), &TestHasher, NOW);
    assert_eq!(
        malformed.outcome,
        Err(ProfileRefusal::Failed {
            code: Some("family.pin_format".to_owned())
        })
    );
    assert_eq!(malformed.accounts, accounts);
    assert_eq!(
        set_local_pin(accounts.clone(), &tom, Some("5678"), None, &TestHasher, NOW).outcome,
        Err(ProfileRefusal::PinRequired)
    );
    // Un code actuel faux coûte un essai, comme à l'ouverture.
    let wrong = set_local_pin(accounts, &tom, Some("5678"), Some("0000"), &TestHasher, NOW);
    assert_eq!(wrong.outcome, Err(ProfileRefusal::PinInvalid { attempts_left: 4.0 }));
    let changed = set_local_pin(wrong.accounts, &tom, Some("5678"), Some("1234"), &TestHasher, NOW);
    assert_eq!(changed.outcome, Ok(true));
    assert!(
        open_account(
            changed.accounts.clone(),
            &tom,
            Some("5678"),
            false,
            true,
            &TestHasher,
            NOW
        )
        .outcome
        .is_ok()
    );
    let unknown = set_local_pin(
        changed.accounts,
        &reference("inconnu"),
        Some("1111"),
        None,
        &TestHasher,
        NOW,
    );
    assert_eq!(unknown.outcome, Err(ProfileRefusal::Unavailable));
}

#[test]
fn the_open_account_reopens_without_its_pin() {
    let accounts = with_pin(two_accounts(), "bbbb2222", "4071");
    // Léa est la session en cours, ouverte par CE processus : la rechoisir referme l'écran, sans code.
    let reopened = open_account(
        accounts.clone(),
        &reference("bbbb2222"),
        None,
        false,
        true,
        &TestHasher,
        NOW,
    );
    assert!(reopened.outcome.is_ok());
    // Sa session RELUE du stockage au démarrage n'a rien prouvé : son code est exigé (S-02).
    let restored = open_account(
        accounts.clone(),
        &reference("bbbb2222"),
        None,
        false,
        false,
        &TestHasher,
        NOW,
    );
    assert_eq!(restored.outcome, Err(ProfileRefusal::PinRequired));
    // Après « Changer de profil », son code est exigé de nouveau.
    let left = leave_account(accounts).accounts;
    assert_eq!(
        open_account(left, &reference("bbbb2222"), None, false, true, &TestHasher, NOW).outcome,
        Err(ProfileRefusal::PinRequired)
    );
}
