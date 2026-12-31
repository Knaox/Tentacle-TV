//! Ce que la porte demande à la Famille, et ce qu'elle répond.
//!
//! Chaque intention est UNE règle du contrat, posée telle quelle : ses champs
//! sont ceux de la règle TypeScript d'origine. L'heure n'est jamais donnée par
//! le client : le cœur la lit sur l'horloge de son hôte.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::answers::{
    FamilyErrorReading, FamilyLimits, FamilyRouteCall, ParentalAgeReading, ParentalLibrariesReading,
    PickerDeviceReading, PickerStayReading, PinLockReading, RefusalReading,
};
use super::callers::ProfileManage;
use super::contract::{
    FamilyCreationAllowed, FamilyMemberRights, FamilyProfileKind, FamilyRights, FamilyRole, FamilySwitches,
};
use super::parental::{GuestParentalCeiling, GuestParentalControls};
use super::parental_age::{ParentalAgeChoice, ParentalRating};
use super::parental_libraries::ParentalLibraryOption;
use super::picker::{PickerListing, PickerStay};
use super::picker_device::PickerDeviceChoice;
use super::pin_entry::{PinEntry, PinPress};
use super::pin_reminder::{FamilyPinReminder, FamilyPinReminderInput};
use super::profile_refusal::ProfileRefusal;
use super::rights::{FamilyRightsContext, PromptsResetTarget};
use super::roles::{FamilyCreationInput, GuestRequestState};
use super::rules::{
    FamilyCounts, FamilyInvitationStatus, InvitationState, InviteBlock, InviteHistory, PinAttemptState,
    PinFailureOutcome, PinGate,
};

/// Les règles du contrat de la Famille, une par intention.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyRulesIntent {
    /// Les bornes et les listes fermées du contrat.
    Limits,
    /// `familyRightsOf` : ce que peut un compte dans sa famille.
    RightsOf {
        role: Option<FamilyRole>,
        member_rights: Option<FamilyMemberRights>,
        switches: FamilySwitches,
        #[serde(default)]
        context: FamilyRightsContext,
    },
    /// `canManageGuest`.
    CanManageGuest {
        rights: FamilyRights,
        created_by: Option<String>,
        actor_user_id: String,
    },
    /// `canResetPrompts`.
    CanResetPrompts {
        rights: FamilyRights,
        target: PromptsResetTarget,
        actor_user_id: String,
    },
    /// `profileManage` : ce qu'une session de profil gère, derrière son code.
    ProfileManage {
        rights: Option<FamilyRights>,
        has_pin: bool,
        #[ts(type = "number")]
        own_guests: i64,
    },
    /// `resolveFamilyCreation`.
    Creation { input: FamilyCreationInput },
    /// `guestRequestState`.
    GuestRequestState { stored: bool, granter_allowed: bool },
    /// `effectiveGuestParental` : le plafond ET le contrôle voulu.
    EffectiveParental {
        ceiling: GuestParentalCeiling,
        wanted: GuestParentalControls,
    },
    /// Le contrôle parental simplifié : les paliers d'âge que la table de
    /// Jellyfin permet, celui du profil, et ce que le plafond en fait.
    ParentalAge {
        ratings: Vec<ParentalRating>,
        controls: GuestParentalControls,
        /// La note maximale du plafond ; absente : pas de plafond, ou sans limite.
        #[serde(default)]
        #[ts(optional, type = "number | null")]
        ceiling: Option<i64>,
    },
    /// `withParentalAge` : le contrôle ENTIER à envoyer pour ce palier.
    ParentalAgeSet {
        controls: GuestParentalControls,
        choice: ParentalAgeChoice,
    },
    /// Les bibliothèques permises au profil ; `toggle` : la case qui bascule.
    ParentalLibraries {
        available: Vec<ParentalLibraryOption>,
        allowed: Option<Vec<String>>,
        #[serde(default)]
        #[ts(optional)]
        toggle: Option<String>,
    },
    /// `familyPinReminder` : « posez votre code PIN », pour qui et où.
    PinReminder { input: FamilyPinReminderInput },
    /// `profileRefusalOf` : ce que l'écran fait d'un refus du serveur.
    Refusal {
        #[ts(type = "number")]
        status: i64,
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Value,
    },
    /// `familyErrorOf` : le refus de la Famille contenu dans une réponse.
    ErrorOf {
        #[serde(default)]
        #[ts(type = "unknown")]
        source: Value,
    },
    /// `pinEntryFor` : le pavé d'un profil, bloqué d'emblée si le serveur l'a dit.
    PinEntryFor { locked_until: Option<String> },
    /// `pressPinDigit`.
    PinPress { entry: PinEntry, digit: String },
    /// `erasePinDigit`.
    PinErase { entry: PinEntry },
    /// `pinRefused`.
    PinRefused { entry: PinEntry, refusal: ProfileRefusal },
    /// `pinLockLapsed` et `pinLockRemainingMs`.
    PinLock { entry: PinEntry },
    /// `pinGate` : peut-on essayer un PIN maintenant ?
    PinGate { state: Option<PinAttemptState> },
    /// `afterPinFailure`.
    PinFailure { state: Option<PinAttemptState> },
    /// `capacityError`.
    Capacity {
        kind: FamilyProfileKind,
        counts: FamilyCounts,
    },
    /// `effectiveInvitationStatus`.
    InvitationStatus { invitation: InvitationState },
    /// `inviteBlock`.
    InviteBlock { history: InviteHistory },
    /// `guestQuotaBlock`.
    GuestQuota {
        #[ts(type = "Array<number>")]
        created_in_last_day: Vec<i64>,
    },
    /// `familyPath` : la méthode et le chemin d'une route, paramètres remplis.
    Route {
        name: String,
        #[serde(default)]
        params: BTreeMap<String, String>,
    },
    /// `defaultProfileColor`.
    ProfileColor { user_id: String },
    /// `normalizeGuestName` : le nom d'un invité tel que la Famille le montre.
    GuestName {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// `guestAccountName` : le nom du compte Jellyfin d'un invité.
    GuestAccountName {
        guest_name: String,
        owner_name: String,
        /// La langue du serveur : `fr`, sinon l'anglais.
        lang: String,
        #[serde(default)]
        #[ts(optional)]
        attempt: Option<i64>,
    },
    /// Le profil retenu par l'appareil (`familyPickerStay.ts`).
    PickerStay {
        listing: PickerListing,
        stay: Option<PickerStay>,
    },
    /// Le choix de l'appareil à l'ouverture (`familyPickerDevice.ts`).
    PickerDevice {
        listing: PickerListing,
        choice: PickerDeviceChoice,
        stay: Option<PickerStay>,
        #[serde(default)]
        #[ts(optional)]
        legacy: Option<bool>,
    },
}

/// Ce que rend chaque règle — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyRulesAnswer {
    // En boîte : la réponse la plus lourde ne doit pas grossir toutes les autres
    // (ni l'énumération de la porte, qui les rassemble).
    Limits(Box<FamilyLimits>),
    RightsOf(FamilyRights),
    CanManageGuest(bool),
    CanResetPrompts(bool),
    ProfileManage(ProfileManage),
    Creation(FamilyCreationAllowed),
    GuestRequestState(GuestRequestState),
    EffectiveParental(GuestParentalCeiling),
    ParentalAge(Box<ParentalAgeReading>),
    ParentalAgeSet(GuestParentalControls),
    ParentalLibraries(ParentalLibrariesReading),
    PinReminder(FamilyPinReminder),
    Refusal(RefusalReading),
    ErrorOf(Option<Box<FamilyErrorReading>>),
    PinEntryFor(PinEntry),
    PinPress(PinPress),
    PinErase(PinEntry),
    PinRefused(PinEntry),
    PinLock(PinLockReading),
    PinGate(PinGate),
    PinFailure(PinFailureOutcome),
    /// Le code du refus (`family.full`, `family.guests_full`), ou rien.
    Capacity(#[serde(deserialize_with = "crate::wire::fixed")] Option<crate::wire::FixedStr>),
    InvitationStatus(FamilyInvitationStatus),
    InviteBlock(Option<InviteBlock>),
    GuestQuota(Option<InviteBlock>),
    Route(FamilyRouteCall),
    ProfileColor(#[serde(deserialize_with = "crate::wire::fixed")] crate::wire::FixedStr),
    /// Rien : il ne reste rien du nom une fois nettoyé.
    GuestName(Option<String>),
    GuestAccountName(String),
    PickerStay(PickerStayReading),
    PickerDevice(PickerDeviceReading),
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyEvent {
    /// La Famille du compte a changé ailleurs (`family:update` du serveur) : une invitation, une réponse, un retrait. Ce qui s'en
    /// montre se périme avec (`freshness`) ; une affiche déjà jugée se juge de nouveau.
    Changed,
    /// Le pavé où se pose un code : le code est parti (`pin_setup`).
    PinSetup { view: super::pin_setup::PinSetupView },
}
