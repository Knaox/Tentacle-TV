//! Le RAIL PAR PROFIL des TV (Apple TV, Android TV) : chaque identité a SA
//! disposition sur CET appareil, et sa préconfiguration, proposée une fois.
//! Purement local à l'appareil — identique avec ou sans serveur.

mod door;
mod profiles;
mod setup;
mod store;
#[cfg(test)]
mod tests;

pub use door::{RailAction, RailAnswer, RailIntent, RailProfile, RailReading, RailSetupReading, handle_rail};
pub use profiles::{
    ProfileRailEntry, ProfileRails, RAIL_LIBRARIES_STORAGE_KEY, RAIL_PROFILES_STORAGE_KEY, RAIL_STORAGE_KEY,
    RailLayout, parse_device_rail, parse_library_counts, parse_profile_rails, profile_rail_of, rail_layout_of,
    same_profile_rail, serialize_device_rail, serialize_library_counts, serialize_profile_rails,
};
pub use setup::{
    RAIL_SETUP_MAX_WAIT_MS, RAIL_SETUP_MIN_LIBRARIES, RailSetupChoice, RailSetupInput, RailSetupLatch,
    RailSetupProfile, RailSetupStatus, decide_rail_setup, is_rail_setup_pending, rail_layout_from_setup,
    rail_setup_target_ids, settle_rail_setup,
};
pub use store::{ActiveRail, RailStore, RailWrite};
