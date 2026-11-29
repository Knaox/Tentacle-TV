//! Les droits de la Famille (`rights`, `callers`, `roles`), face aux cas
//! communs écrits par le TypeScript (`familyRights.parity.test.ts`).

use serde::Deserialize;
use serde_json::Value;

use super::callers::{profile_manage, rights_reach_something};
use super::contract::{FamilyManageGuests, FamilyMemberRights, FamilyRights, FamilyRole, FamilySwitches};
use super::rights::{FamilyRightsContext, PromptsResetTarget, can_manage_guest, can_reset_prompts, family_rights_of};
use super::roles::{
    FamilyCreationInput, creation_right_value, guest_request_state, is_restrictable_member, resolve_family_creation,
};
use super::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
struct MemberProfile {
    kind: String,
    #[serde(default)]
    parent: Option<bool>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    FamilyRightsOf {
        role: Option<FamilyRole>,
        member_rights: Option<FamilyMemberRights>,
        switches: FamilySwitches,
        #[serde(default)]
        context: FamilyRightsContext,
    },
    CanManageGuest {
        rights: FamilyRights,
        created_by: Option<String>,
        actor: String,
    },
    CanResetPrompts {
        rights: FamilyRights,
        target: PromptsResetTarget,
        actor: String,
    },
    RightsReachSomething {
        rights: FamilyRights,
        own_guests: i64,
    },
    ProfileManage {
        rights: Option<FamilyRights>,
        has_pin: bool,
        own_guests: i64,
    },
    ResolveFamilyCreation {
        input: FamilyCreationInput,
    },
    GuestRequestState {
        stored: bool,
        granter_allowed: bool,
    },
    CreationRightValue {
        #[serde(default)]
        value: Value,
    },
    IsRestrictableMember {
        profile: MemberProfile,
        is_administrator: Option<bool>,
    },
}

fn run(op: Op) -> Value {
    match op {
        Op::FamilyRightsOf {
            role,
            member_rights,
            switches,
            context,
        } => json(family_rights_of(role, member_rights.as_ref(), &switches, &context)),
        Op::CanManageGuest {
            rights,
            created_by,
            actor,
        } => json(can_manage_guest(&rights, created_by.as_deref(), &actor)),
        Op::CanResetPrompts { rights, target, actor } => json(can_reset_prompts(&rights, &target, &actor)),
        Op::RightsReachSomething { rights, own_guests } => json(rights_reach_something(&rights, own_guests)),
        Op::ProfileManage {
            rights,
            has_pin,
            own_guests,
        } => json(profile_manage(rights.as_ref(), has_pin, own_guests)),
        Op::ResolveFamilyCreation { input } => json(resolve_family_creation(&input)),
        Op::GuestRequestState {
            stored,
            granter_allowed,
        } => json(guest_request_state(stored, granter_allowed)),
        Op::CreationRightValue { value } => json(creation_right_value(&value)),
        Op::IsRestrictableMember {
            profile,
            is_administrator,
        } => json(is_restrictable_member(&profile.kind, profile.parent, is_administrator)),
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/rights.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

#[test]
fn a_code_opens_the_door_never_more_rights() {
    let switches = FamilySwitches {
        families: true,
        guests: true,
        guest_requests: None,
    };
    let member = family_rights_of(
        Some(FamilyRole::Member),
        None,
        &switches,
        &FamilyRightsContext::default(),
    );
    assert_eq!(member.manage_guests, FamilyManageGuests::Own);
    // Un membre sans invité à lui : rien à gérer, pas même un code à demander.
    let nothing = profile_manage(Some(&member), false, 0);
    assert_eq!((nothing.manage, nothing.needs_pin), (None, false));
    // Avec un invité à lui : il gérerait avec un code — et le code ne donne que SES droits.
    assert!(profile_manage(Some(&member), false, 1).needs_pin);
    assert_eq!(profile_manage(Some(&member), true, 1).manage, Some(member));
}
