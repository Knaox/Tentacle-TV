//! L'ACCUEIL — la mise en page de ses rangées (`layout`), « Reprendre » et
//! « Prochains épisodes » (`next_up`), « Derniers ajouts » (`latest`), sa
//! bannière (`hero`).

pub mod billboard;
pub mod door;
pub mod extension_rows;
pub mod extension_rows_kept;
#[cfg(test)]
mod extension_rows_tests;
pub mod hero;
pub mod hero_door;
pub mod latest;
pub mod latest_plan;
pub mod layout;
pub mod next_up;
pub mod prefs;
#[cfg(test)]
mod prefs_tests;
pub mod reco_hero;
pub mod scene;
#[cfg(test)]
mod tests;
