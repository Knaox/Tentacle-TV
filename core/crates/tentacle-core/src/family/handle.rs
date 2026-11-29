//! L'aiguillage de la Famille : chaque intention vers SA règle, rien d'autre.

use super::answers::{
    FamilyErrorReading, FamilyRouteCall, ParentalAgeReading, ParentalLibrariesReading, PickerDeviceReading,
    PickerStayReading, PinLockReading, RefusalReading, family_limits,
};
use super::callers::profile_manage;
use super::intents::{FamilyRulesAnswer as FamilyAnswer, FamilyRulesIntent as FamilyIntent};
use super::parental::effective_guest_parental;
use super::parental_age::{
    capped_by_ceiling, current_capped_by_ceiling, current_parental_age, parental_age_choices, parental_age_slots,
    with_parental_age,
};
use super::parental_libraries::{parental_libraries_count, parental_library_rows, toggle_parental_library};
use super::picker::{picker_stay_checked, picker_stay_state, stay_overrides_picker};
use super::picker_device::{
    desktop_launch_policy, device_at_launch, device_proposes, launch_allowed, launch_asked_by_server,
    picker_stay_initial,
};
use super::pin_entry::{
    erase_pin_digit, pin_entry_for, pin_lock_lapsed, pin_lock_remaining_ms, pin_refused, press_pin_digit,
};
use super::pin_reminder::family_pin_reminder;
use super::profile_refusal::{profile_refusal_of, refusal_reloads_profiles};
use super::protocol::{family_error_key, family_error_of};
use super::rights::{can_manage_guest, can_reset_prompts, family_rights_of};
use super::roles::{guest_request_state, resolve_family_creation};
use super::routes::{family_path, family_route};
use super::rules::{
    after_pin_failure, capacity_error, default_profile_color, effective_invitation_status, guest_account_name,
    guest_quota_block, invite_block, normalize_guest_name, pin_gate,
};
use crate::door::Refusal;

/// Une route inconnue du contrat, ou un paramètre de chemin manquant.
pub const REFUSAL_ROUTE_INVALID: &str = "family_route_invalid";

pub fn handle_rules(intent: FamilyIntent, now: i64) -> Result<FamilyAnswer, Refusal> {
    Ok(match intent {
        FamilyIntent::Limits => FamilyAnswer::Limits(Box::new(family_limits())),
        FamilyIntent::RightsOf {
            role,
            member_rights,
            switches,
            context,
        } => FamilyAnswer::RightsOf(family_rights_of(role, member_rights.as_ref(), &switches, &context)),
        FamilyIntent::CanManageGuest {
            rights,
            created_by,
            actor_user_id,
        } => FamilyAnswer::CanManageGuest(can_manage_guest(&rights, created_by.as_deref(), &actor_user_id)),
        FamilyIntent::CanResetPrompts {
            rights,
            target,
            actor_user_id,
        } => FamilyAnswer::CanResetPrompts(can_reset_prompts(&rights, &target, &actor_user_id)),
        FamilyIntent::ProfileManage {
            rights,
            has_pin,
            own_guests,
        } => FamilyAnswer::ProfileManage(profile_manage(rights.as_ref(), has_pin, own_guests)),
        FamilyIntent::Creation { input } => FamilyAnswer::Creation(resolve_family_creation(&input)),
        FamilyIntent::GuestRequestState {
            stored,
            granter_allowed,
        } => FamilyAnswer::GuestRequestState(guest_request_state(stored, granter_allowed)),
        FamilyIntent::EffectiveParental { ceiling, wanted } => {
            FamilyAnswer::EffectiveParental(effective_guest_parental(&ceiling, &wanted))
        }
        FamilyIntent::ParentalAge {
            ratings,
            controls,
            ceiling,
        } => {
            let choices = parental_age_choices(&ratings);
            let current = current_parental_age(&choices, &controls, &ratings);
            FamilyAnswer::ParentalAge(Box::new(ParentalAgeReading {
                slots: parental_age_slots(&choices, &current),
                capped: choices
                    .iter()
                    .map(|choice| capped_by_ceiling(choice, ceiling))
                    .collect(),
                current_capped: current_capped_by_ceiling(&choices, &current, ceiling),
                choices,
                current,
            }))
        }
        FamilyIntent::ParentalAgeSet { controls, choice } => {
            FamilyAnswer::ParentalAgeSet(with_parental_age(&controls, &choice))
        }
        FamilyIntent::ParentalLibraries {
            available,
            allowed,
            toggle,
        } => FamilyAnswer::ParentalLibraries(ParentalLibrariesReading {
            rows: parental_library_rows(&available, allowed.as_deref()),
            count: parental_libraries_count(&available, allowed.as_deref()),
            toggled: toggle.map(|id| toggle_parental_library(&available, allowed.as_deref(), &id)),
        }),
        FamilyIntent::PinReminder { input } => FamilyAnswer::PinReminder(family_pin_reminder(&input)),
        FamilyIntent::Refusal { status, body } => {
            let refusal = profile_refusal_of(status, &body);
            FamilyAnswer::Refusal(RefusalReading {
                reloads_profiles: refusal_reloads_profiles(&refusal),
                refusal,
            })
        }
        FamilyIntent::ErrorOf { source } => FamilyAnswer::ErrorOf(family_error_of(&source).map(|error| {
            Box::new(FamilyErrorReading {
                key: family_error_key(&error.code),
                error,
            })
        })),
        FamilyIntent::PinEntryFor { locked_until } => {
            FamilyAnswer::PinEntryFor(pin_entry_for(locked_until.as_deref(), now))
        }
        FamilyIntent::PinPress { entry, digit } => FamilyAnswer::PinPress(press_pin_digit(&entry, &digit)),
        FamilyIntent::PinErase { entry } => FamilyAnswer::PinErase(erase_pin_digit(&entry)),
        FamilyIntent::PinRefused { entry, refusal } => FamilyAnswer::PinRefused(pin_refused(&entry, &refusal)),
        FamilyIntent::PinLock { entry } => FamilyAnswer::PinLock(PinLockReading {
            lapsed: pin_lock_lapsed(&entry, now),
            remaining_ms: pin_lock_remaining_ms(&entry, now),
        }),
        FamilyIntent::PinGate { state } => FamilyAnswer::PinGate(pin_gate(state.as_ref(), now)),
        FamilyIntent::PinFailure { state } => FamilyAnswer::PinFailure(after_pin_failure(state.as_ref(), now)),
        FamilyIntent::Capacity { kind, counts } => FamilyAnswer::Capacity(capacity_error(kind, &counts)),
        FamilyIntent::InvitationStatus { invitation } => {
            FamilyAnswer::InvitationStatus(effective_invitation_status(&invitation, now))
        }
        FamilyIntent::InviteBlock { history } => FamilyAnswer::InviteBlock(invite_block(&history, now)),
        FamilyIntent::GuestQuota { created_in_last_day } => {
            FamilyAnswer::GuestQuota(guest_quota_block(&created_in_last_day, now))
        }
        FamilyIntent::Route { name, params } => {
            let params: Vec<(&str, &str)> = params
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect();
            let route = family_route(&name).ok_or(Refusal(REFUSAL_ROUTE_INVALID))?;
            FamilyAnswer::Route(FamilyRouteCall {
                method: route.method,
                path: family_path(&name, &params).ok_or(Refusal(REFUSAL_ROUTE_INVALID))?,
                callers: route.callers,
            })
        }
        FamilyIntent::ProfileColor { user_id } => FamilyAnswer::ProfileColor(default_profile_color(&user_id)),
        FamilyIntent::GuestName { raw } => FamilyAnswer::GuestName(normalize_guest_name(&raw)),
        FamilyIntent::GuestAccountName {
            guest_name,
            owner_name,
            lang,
            attempt,
        } => FamilyAnswer::GuestAccountName(guest_account_name(
            &guest_name,
            &owner_name,
            lang == "fr",
            attempt.unwrap_or(1),
        )),
        FamilyIntent::PickerStay { listing, stay } => FamilyAnswer::PickerStay(PickerStayReading {
            state: stay.as_ref().map(|stay| picker_stay_state(&listing, stay, now)),
            overrides_picker: stay_overrides_picker(&listing, stay.as_ref(), now),
            checked: picker_stay_checked(&listing, stay.as_ref(), now),
        }),
        FamilyIntent::PickerDevice {
            listing,
            choice,
            stay,
            legacy,
        } => FamilyAnswer::PickerDevice(PickerDeviceReading {
            policy: desktop_launch_policy(&listing),
            allowed: launch_allowed(&listing),
            asked_by_server: launch_asked_by_server(&listing, legacy),
            proposes: device_proposes(&listing, choice),
            at_launch: device_at_launch(&listing, choice),
            stay_initial: picker_stay_initial(&listing, choice, stay.as_ref(), now),
        }),
    })
}
