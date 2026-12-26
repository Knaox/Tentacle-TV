//! Domaine `family` : la Famille, « Qui regarde ? », le PIN.

pub use tentacle_core::family::{FamilyAnswer, FamilyEvent, FamilyIntent};
// ── comptes : la Famille sans serveur, « Qui regarde ? », le pavé, la Famille du serveur.
pub use tentacle_core::family::contract::{FamilyMemberRights, FamilyProfileKind};
pub use tentacle_core::family::direct::sheet::SheetGesture as DirectFamilyGesture;
pub use tentacle_core::family::direct::{
    DirectFamilyAnswer, DirectFamilyIntent, FamilySource as DirectFamilySource, FamilyTile as DirectFamilyTile,
    FamilyView as DirectFamilyView, GuestsBlock as DirectFamilyGuestsBlock, JoinOffer as DirectFamilyJoinOffer,
};
pub use tentacle_core::family::pin_entry::{PinEntry, PinPhase, PinPress};
pub use tentacle_core::family::profile_refusal::ProfileRefusal;
pub use tentacle_core::family::{
    FamilyRulesAnswer, FamilyRulesIntent, FamilyServerAnswer, FamilyServerIntent, ServerFamily,
};
// ── comptes : ce que Réglages › Famille offre avec un serveur (gestes permis, par profil).
pub use tentacle_core::family::client::{
    CandidateView, IncomingInvitation, candidate_view, pick_poster_invitation, profile_color_stops,
};
pub use tentacle_core::family::client::{FamilyReading as ServerFamilyReading, ProfileReading as ServerProfileReading};
// ── comptes : « Qui regarde ? », la machine entière (la question, les profils, le choix, l'offre).
pub use tentacle_core::family::who::{
    WhoBoard, WhoCaption, WhoExits, WhoFace, WhoFresh, WhoMessage, WhoOffer, WhoOpening, WhoPicked, WhoTile,
};
pub use tentacle_core::family::{FamilySessionAnswer, FamilySessionIntent, FamilyWhoAnswer, FamilyWhoIntent};
// ── comptes : les gestes typés de la Famille, l'ordre des fenêtres du démarrage.
pub use tentacle_core::family::gestures::{
    FamilyGestureAnswer, FamilyGestureIntent, FamilyGuestlistEntry, FamilyInvitationReply, FamilyParentalChoices,
    FamilyProfileLibraries, FamilyRight,
};
pub use tentacle_core::family::startup::{StartupWindow, startup_ahead};
// ── comptes : le contrôle parental d'un invité ou d'un membre mineur, à l'écran.
pub use tentacle_core::family::parental::{
    AccessScheduleDto, GuestParentalCeiling, GuestParentalControls, guest_parental_none,
};
pub use tentacle_core::family::parental_age::ParentalRating;
pub use tentacle_core::family::parental_model;
// ── comptes : « Qui regarde ? » à l'ouverture d'une session (K-17), la proposition du code PIN (K-18).
pub use tentacle_core::family::picker_opening::{
    LAUNCH_CHECK_BUDGET_MS,
};
pub use tentacle_core::family::pin_reminder::FamilyPinReminder;
pub use tentacle_core::family::pin_startup::{
    PIN_STARTUP_SETTLE_MS, PinStartupChoice, PinStartupEffect, PinStartupScene, PinStartupStep, pin_startup_effect,
    pin_startup_proposes, pin_startup_step,
};
// ── administration : les familles composées par l'administrateur (`family.adminFamilies`).
pub use tentacle_core::family::admin_families::{
    ADMIN_CANDIDATES_SEARCH_DELAY_MS, AdminFamiliesView, AdminFamilyCandidate, AdminFamilyCard, AdminFamilyProfile,
    AdminMemberDraft, AdminMemberRole, ComposeProblem, compose_problem,
};
pub use tentacle_core::family::{AdminFamiliesAnswer, AdminFamiliesIntent};
