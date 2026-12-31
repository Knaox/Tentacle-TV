//! LA FAMILLE — axe 4 : profils, rôles, droits, contrôle parental, en direct et avec serveur.
//!
//! Le contrat et les règles de `packages/shared/src/family/` (recopiés octet
//! pour octet dans le backend), portés à l'identique. En mode SERVEUR rien ne
//! se décide ici à la place du serveur : le cœur applique ce qu'il dit, et ces
//! règles ne servent qu'à ne pas offrir un geste voué au refus. Le serveur
//! pourra, lui, charger ces mêmes règles (fin des miroirs).

pub mod admin_families;
mod admin_families_door;
#[cfg(test)]
mod admin_families_tests;
mod answers;
pub mod callers;
pub mod candidates;
#[cfg(test)]
mod candidates_tests;
pub mod client;
pub mod contract;
pub mod direct;
#[cfg(test)]
mod door_tests;
mod features;
pub mod gestures;
mod handle;
mod intents;
pub mod iso_date;
pub mod limits;
pub mod mobile;
pub mod page;
pub mod parental;
pub mod parental_age;
pub mod parental_libraries;
pub mod parental_model;
#[cfg(test)]
mod parental_model_tests;
#[cfg(test)]
mod parental_simple_tests;
#[cfg(test)]
mod parental_tests;
pub mod picker;
pub mod picker_device;
pub mod picker_device_store;
pub mod picker_door;
#[cfg(test)]
mod picker_door_tests;
pub mod picker_launch;
mod picker_memory;
pub mod picker_mirror;
#[cfg(test)]
mod picker_mirror_tests;
pub mod picker_opening;
#[cfg(test)]
mod picker_opening_tests;
pub mod picker_setting;
#[cfg(test)]
mod picker_tests;
pub mod picker_tiles;
pub mod pin_entry;
#[cfg(test)]
mod pin_entry_tests;
pub mod pin_reminder;
pub mod pin_setup;
pub mod pin_startup;
#[cfg(test)]
mod pin_startup_tests;
pub mod profile_refusal;
pub mod profile_session;
pub mod profile_session_write;
pub mod prompts_reset;
pub mod protocol;
#[cfg(test)]
mod protocol_tests;
pub mod rights;
#[cfg(test)]
mod rights_tests;
pub mod roles;
pub mod routes;
pub mod rules;
pub mod screen_answers;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod server;
#[cfg(test)]
mod server_tests;
mod session_door;
#[cfg(test)]
mod session_tests;
pub mod startup;
#[cfg(test)]
pub(crate) mod testing;
pub mod who;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

pub use admin_families_door::{AdminFamiliesAnswer, AdminFamiliesIntent};
pub use answers::{
    FamilyErrorReading, FamilyLimits, FamilyRouteCall, ParentalAgeReading, ParentalLibrariesReading,
    PickerDeviceReading, PickerStayReading, PinLockReading, RefusalReading, family_limits,
};
pub use client::{FamilyClientAnswer, FamilyClientIntent};
pub use direct::{DirectFamilyAnswer, DirectFamilyIntent};
pub use features::{FAMILY_GUESTS, FAMILY_PROFILES, FEATURES};
pub use gestures::{FamilyGestureAnswer, FamilyGestureIntent};
pub use handle::REFUSAL_ROUTE_INVALID;
pub use intents::{FamilyEvent, FamilyRulesAnswer, FamilyRulesIntent};
pub use page::{FamilyPageAnswer, FamilyPageIntent};
pub use screen_door::{FamilyScreenAnswer, FamilyScreenIntent};
pub use server::{FamilyServerAnswer, FamilyServerIntent, ServerFamily};
pub use session_door::{
    FamilySessionAnswer, FamilySessionIntent, MobileLaunchReading, PickerLaunchReading, ProfileSessionReading,
    REFUSAL_PROFILE_SESSION,
};
pub use startup::{FamilyStartupAnswer, FamilyStartupIntent};
pub use who::{FamilyWhoAnswer, FamilyWhoIntent};

/// Ce qu'un client demande à ce domaine. Chaque groupe est en boîte : une
/// intention lourde ne doit pas grossir toutes les autres (ni la porte).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum FamilyIntent {
    /// Les règles du contrat (`rightsOf`, `refusal`, `pinPress`, `route`…).
    Rules(Box<FamilyRulesIntent>),
    /// Le lancement de « Qui regarde ? » et la session de profil (`pickerLaunch`, `profileEnter`…).
    Session(Box<FamilySessionIntent>),
    /// Ce que Réglages › Famille offre (`overview`, `rightsSummary`, `poster`…).
    Client(Box<FamilyClientIntent>),
    /// La Famille SANS serveur (`directFamily`, `directFamilyJoin`…).
    Direct(Box<DirectFamilyIntent>),
    /// La Famille DU SERVEUR, telle qu'il la rend (`serverFamily`), et la proposition du code PIN.
    Server(Box<FamilyServerIntent>),
    /// Les familles composées par l'administration (`adminFamilies`, `adminCreateFamily`…).
    AdminFamilies(Box<AdminFamiliesIntent>),
    /// Les règles des écrans : contrôle parental, ouverture de « Qui regarde ? », code PIN conseillé.
    Screen(Box<FamilyScreenIntent>),
    /// « Qui regarde ? », la machine entière (`whoOpening`, `whoBoard`, `whoPick`, `whoOffer`…).
    Who(Box<FamilyWhoIntent>),
    /// La page « Famille » et la fiche d'un profil, dans les deux modes (`familyPage`, `familyPerson`…).
    Page(Box<FamilyPageIntent>),
    /// Chaque geste de la Famille, typé, dans les deux modes (`familyInvite`, `familySetOwnPin`…).
    Gesture(Box<FamilyGestureIntent>),
    /// Le démarrage : l'ordre des fenêtres, le premier lancement d'un profil (`startupTurn`, `firstRun`…).
    Startup(Box<FamilyStartupIntent>),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum FamilyAnswer {
    Rules(FamilyRulesAnswer),
    Session(FamilySessionAnswer),
    Client(FamilyClientAnswer),
    Direct(DirectFamilyAnswer),
    Server(FamilyServerAnswer),
    AdminFamilies(AdminFamiliesAnswer),
    Screen(FamilyScreenAnswer),
    Who(FamilyWhoAnswer),
    Page(FamilyPageAnswer),
    Gesture(FamilyGestureAnswer),
    Startup(FamilyStartupAnswer),
}

pub async fn handle(context: &CoreContext, intent: FamilyIntent) -> Result<FamilyAnswer, Refusal> {
    // L'heure n'est jamais donnée par le client : c'est celle de l'hôte.
    let now = context.now_ms();
    match intent {
        FamilyIntent::Rules(intent) => Ok(FamilyAnswer::Rules(handle::handle_rules(*intent, now)?)),
        FamilyIntent::Session(intent) => Ok(FamilyAnswer::Session(
            session_door::handle_session(context, *intent).await?,
        )),
        FamilyIntent::Client(intent) => Ok(FamilyAnswer::Client(client::handle_client(context, *intent).await?)),
        FamilyIntent::Direct(intent) => {
            let wrap = intent.answer();
            let view = direct::handle_direct_family(context, *intent).await?;
            Ok(FamilyAnswer::Direct(wrap(Box::new(view))))
        }
        FamilyIntent::Server(intent) => Ok(FamilyAnswer::Server(server::handle_server(context, *intent).await?)),
        FamilyIntent::AdminFamilies(intent) => Ok(FamilyAnswer::AdminFamilies(
            admin_families_door::handle_admin_families(context, *intent).await?,
        )),
        FamilyIntent::Screen(intent) => Ok(FamilyAnswer::Screen(screen_door::handle(*intent))),
        FamilyIntent::Who(intent) => Ok(FamilyAnswer::Who(who::handle_who(context, *intent).await?)),
        FamilyIntent::Page(intent) => Ok(FamilyAnswer::Page(page::handle_page(context, *intent).await?)),
        FamilyIntent::Gesture(intent) => Ok(FamilyAnswer::Gesture(gestures::handle_gesture(context, *intent).await?)),
        FamilyIntent::Startup(intent) => Ok(FamilyAnswer::Startup(startup::handle_startup(context, *intent).await?)),
    }
}
