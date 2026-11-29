//! Le lancement de « Qui regarde ? » et la session de profil, face aux cas
//! communs écrits par le TypeScript (`familySession.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::mobile::*;
use super::picker::{PickerListing, PickerStay};
use super::picker_device::PickerDeviceChoice;
use super::picker_launch::*;
use super::profile_session::*;
use super::profile_session_write::*;
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Launch {
        listing: PickerListing,
        held: Option<HeldProfile>,
        stay: Option<PickerStay>,
        now: i64,
    },
    PinLock {
        user_id: String,
        has_pin: bool,
        opens_without_pin: Vec<Option<String>>,
    },
    MobileGate {
        capable: bool,
        #[serde(default)]
        family_version: Option<f64>,
        offline: bool,
        has_account_session: bool,
        #[serde(default)]
        picker_required: Option<bool>,
    },
    MemoryKey {
        server_url: String,
        account_id: String,
    },
    MobileStay {
        raw: Option<String>,
        server_url: String,
        account_id: String,
        stay: Option<PickerStay>,
    },
    MobileChoice {
        raw: Option<String>,
        server_url: String,
        account_id: String,
        choice: PickerDeviceChoice,
    },
    MobileLaunch {
        listing: PickerListing,
        held: Option<HeldProfile>,
        choice: PickerDeviceChoice,
        last_picked: Option<PickerStay>,
        now: i64,
        capable: bool,
    },
    Invitations {
        expires_at: Vec<String>,
        now: i64,
    },
    SessionRead {
        keys: SessionKeys,
    },
    Enter {
        keys: SessionKeys,
        grant: ProfileGrant,
        escrowed: bool,
    },
    Return {
        keys: SessionKeys,
        #[serde(default)]
        restored_token: Option<String>,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::Launch {
            listing,
            held,
            stay,
            now,
        } => value!({
            "launch": picker_launch(&listing, held.as_ref(), stay.as_ref(), now),
            "shows": show_picker_at_launch(&listing),
            "personal": personal_picker_profile(&listing).map(|profile| &profile.user_id),
            "current": current_picker_profile(&listing).map(|profile| &profile.user_id),
            "locked": listing.profiles.iter().map(|profile| is_picker_profile_locked(profile.locked_until.as_deref(), now)).collect::<Vec<_>>(),
        }),
        Op::PinLock {
            user_id,
            has_pin,
            opens_without_pin,
        } => json(picker_shows_pin_lock(&user_id, has_pin, &opens_without_pin)),
        Op::MobileGate {
            capable,
            family_version,
            offline,
            has_account_session,
            picker_required,
        } => {
            let gate = MobileProfilesGate {
                capable,
                family_version,
                offline,
                has_account_session,
            };
            value!({ "enabled": mobile_profiles_enabled(&gate), "canSwitch": can_switch_mobile_profile(&gate, picker_required) })
        }
        Op::MemoryKey { server_url, account_id } => json(mobile_memory_key(&server_url, &account_id)),
        Op::MobileStay {
            raw,
            server_url,
            account_id,
            stay,
        } => value!({
            "read": read_mobile_stay(raw.as_deref(), &server_url, &account_id),
            "written": write_mobile_stay(raw.as_deref(), &server_url, &account_id, stay.as_ref()),
        }),
        Op::MobileChoice {
            raw,
            server_url,
            account_id,
            choice,
        } => value!({
            "read": read_mobile_launch_choice(raw.as_deref(), &server_url, &account_id),
            "written": write_mobile_launch_choice(raw.as_deref(), &server_url, &account_id, choice),
            "proposes": mobile_proposes_at_launch(choice),
        }),
        Op::MobileLaunch {
            listing,
            held,
            choice,
            last_picked,
            now,
            capable,
        } => {
            let asked = mobile_launch_asked(&listing, capable);
            value!({
                "asked": asked,
                "launch": mobile_profile_launch(&listing, held.as_ref(), choice, last_picked.as_ref(), now, asked),
                "stayInitial": mobile_stay_initial(&listing, choice, last_picked.as_ref(), now, asked),
                "stale": mobile_stay_is_stale(&listing, last_picked.as_ref(), now),
            })
        }
        Op::Invitations { expires_at, now } => json(pending_invitation_count(&expires_at, now)),
        Op::SessionRead { keys } => value!({
            "marker": profile_marker_in(&keys),
            "escrowed": account_escrowed_in(&keys),
            "accountSession": account_session_in(&keys),
            "accountToken": account_token_in(&keys),
            "accountUserId": account_user_id_in(&keys),
            "userId": stored_user_id_of(keys.user.as_deref()),
            "forget": forget_profile_session(),
        }),
        Op::Enter { keys, grant, escrowed } => value!({
            "writes": enter_profile(&keys, &grant, escrowed),
            "record": profile_user_record(&grant),
        }),
        Op::Return { keys, restored_token } => json(return_to_account(&keys, restored_token.as_deref())),
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/session.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn a_profile_session_never_reads_as_an_administrator() {
    let grant: ProfileGrant = serde_json::from_value(value!({
        "token": "t", "user": { "id": "lea", "name": "" },
        "profile": { "id": "lea", "name": "Léa", "kind": "member", "color": "teal", "imageTag": null, "hasPin": false },
    }))
    .expect("un octroi");
    assert_eq!(
        profile_user_record(&grant),
        r#"{"Id":"lea","Name":"Léa","Policy":{"IsAdministrator":false}}"#
    );
    // Sans session active, rien ne peut être mis de côté : on n'entre pas.
    assert_eq!(enter_profile(&SessionKeys::default(), &grant, false), None);
}
