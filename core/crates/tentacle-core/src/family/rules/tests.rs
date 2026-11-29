//! Les règles de `familyRules.ts`, face aux cas communs écrits par le
//! TypeScript (`familyRules.parity.test.ts`).

use serde::Deserialize;
use serde_json::Value;

use super::*;
use crate::family::contract::{FamilyProfileKind, FamilySwitches};
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    IsValidPin {
        #[serde(default)]
        value: Value,
    },
    PinGate {
        state: Option<PinAttemptState>,
        now: i64,
    },
    PinLockDuration {
        lock_count: i64,
    },
    AfterPinFailure {
        state: Option<PinAttemptState>,
        now: i64,
    },
    CapacityError {
        kind: FamilyProfileKind,
        counts: FamilyCounts,
    },
    CanAcceptInvitation {
        counts: FamilyCounts,
    },
    EffectiveInvitationStatus {
        invitation: InvitationState,
        now: i64,
    },
    InviteBlock {
        history: InviteHistory,
        now: i64,
    },
    GuestQuotaBlock {
        created: Vec<i64>,
        now: i64,
    },
    SameUserId {
        a: String,
        b: String,
    },
    IsProfileColor {
        #[serde(default)]
        value: Value,
    },
    DefaultProfileColor {
        user_id: String,
    },
    IsProfileKindAllowed {
        kind: FamilyProfileKind,
        switches: FamilySwitches,
    },
    IsPickerRequired {
        count: i64,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::IsValidPin { value } => json(is_valid_pin(&value)),
        Op::PinGate { state, now } => json(pin_gate(state.as_ref(), now)),
        Op::PinLockDuration { lock_count } => json(pin_lock_duration(lock_count)),
        Op::AfterPinFailure { state, now } => json(after_pin_failure(state.as_ref(), now)),
        Op::CapacityError { kind, counts } => json(capacity_error(kind, &counts)),
        Op::CanAcceptInvitation { counts } => json(can_accept_invitation(&counts)),
        Op::EffectiveInvitationStatus { invitation, now } => json(effective_invitation_status(&invitation, now)),
        Op::InviteBlock { history, now } => json(invite_block(&history, now)),
        Op::GuestQuotaBlock { created, now } => json(guest_quota_block(&created, now)),
        Op::SameUserId { a, b } => json(same_user_id(&a, &b)),
        Op::IsProfileColor { value } => json(is_profile_color(&value)),
        Op::DefaultProfileColor { user_id } => json(default_profile_color(&user_id)),
        Op::IsProfileKindAllowed { kind, switches } => json(is_profile_kind_allowed(kind, &switches)),
        Op::IsPickerRequired { count } => json(is_picker_required(count)),
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/rules.cases.json");
    assert!(cases.len() >= 120, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn a_fifth_failure_locks_and_the_lock_grows() {
    let mut state: Option<PinAttemptState> = None;
    let mut now = 0;
    for _ in 0..4 {
        let outcome = after_pin_failure(state.as_ref(), now);
        assert_eq!(outcome.locked_until, None);
        state = Some(outcome.state);
    }
    let first = after_pin_failure(state.as_ref(), now);
    assert_eq!(first.locked_until, Some(15 * 60_000));
    assert!(pin_gate(Some(&first.state), now).locked);
    // Le blocage échu : cinq nouveaux essais, et le blocage suivant dure plus.
    now = 15 * 60_000;
    assert_eq!(pin_gate(Some(&first.state), now).attempts_left, Some(5));
    state = Some(first.state);
    for _ in 0..4 {
        state = Some(after_pin_failure(state.as_ref(), now).state);
    }
    assert_eq!(
        after_pin_failure(state.as_ref(), now).locked_until,
        Some(now + 3_600_000)
    );
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum NameOp {
    NormalizeGuestName {
        #[serde(default)]
        raw: Value,
    },
    GuestAccountName {
        guest_name: String,
        owner_name: String,
        lang: String,
        #[serde(default)]
        attempt: Option<i64>,
    },
}

#[test]
fn guest_names_match_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<NameOp, Value>("family/names.cases.json");
    assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            NameOp::NormalizeGuestName { raw } => json(normalize_guest_name(&raw)),
            NameOp::GuestAccountName {
                guest_name,
                owner_name,
                lang,
                attempt,
            } => json(guest_account_name(
                &guest_name,
                &owner_name,
                lang == "fr",
                attempt.unwrap_or(1),
            )),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}
