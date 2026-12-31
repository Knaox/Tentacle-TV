//! CE QUI SE LIT ET S'ÉCRIT CHEZ JELLYFIN — au nom du compte de la session,
//! par `context.jellyfin()` : en direct avec le jeton de l'utilisateur, ou par
//! le proxy du serveur Tentacle. Les chemins sont ceux des clients
//! d'aujourd'hui ; les règles qui font d'une réponse une rangée sont celles,
//! pures, des autres dossiers du domaine.
//!
//! Chaque requête se prouve contre des réponses de RÉFÉRENCE
//! (`core/contract/jellyfin/`), rejouées hors ligne, dans les deux modes.

pub mod account;
pub mod banner;
pub mod browse_cards;
pub mod card_model;
pub mod cards;
#[cfg(test)]
mod cards_by_ids_tests;
pub mod cards_door;
#[cfg(test)]
mod cards_tests;
pub mod data_door;
#[cfg(test)]
mod data_tests;
pub mod detail;
#[cfg(test)]
mod detail_tests;
pub mod door;
pub mod fetch;
pub mod hero_quality;
pub mod hero_slides;
#[cfg(test)]
mod hero_slides_tests;
pub mod hero_text;
pub mod home;
#[cfg(test)]
mod home_banner_tests;
pub mod home_page;
#[cfg(test)]
mod home_page_tests;
pub mod home_parts;
pub mod home_resume;
#[cfg(test)]
mod home_resume_tests;
pub mod home_scene;
pub mod languages;
pub mod latest;
#[cfg(test)]
mod latest_tests;
pub mod libraries;
pub mod libraries_memo;
#[cfg(test)]
mod logo_tests;
pub mod platform_filter;
#[cfg(test)]
mod recorded_tests;
pub mod search;
#[cfg(test)]
pub(crate) mod tests;
pub mod user_list_groups;
pub mod user_list_view;
#[cfg(test)]
mod user_list_view_tests;
pub mod watchlist_upkeep;
