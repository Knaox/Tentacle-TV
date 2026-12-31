//! LA FICHE d'un titre — son état de visionnage et l'épisode à lancer
//! (`watch_state`), la saison qu'elle ouvre (`seasons`), sa note et l'identité
//! sous laquelle il se note (`ratings`), les images de sa carte (`images`).

pub mod bill;
pub mod cast_credits;
#[cfg(test)]
mod cast_credits_tests;
pub mod door;
pub mod extra_labels;
pub mod extras;
#[cfg(test)]
mod extras_tests;
pub mod fiche_door;
pub mod fiche_words;
pub mod images;
pub mod iso_date;
pub mod item_extras;
pub mod license;
pub mod missing_metadata;
pub mod offline_scrub;
pub mod person;
pub mod person_page;
#[cfg(test)]
mod person_tests;
pub mod personal;
pub mod personal_door;
#[cfg(test)]
mod personal_tests;
#[cfg(test)]
mod play_pill_tests;
pub mod ratings;
pub mod saga;
pub mod season_view;
pub mod seasons;
#[cfg(test)]
mod tests;
pub mod title_identity;
pub mod title_play;
pub mod title_sheet;
#[cfg(test)]
mod title_sheet_tests;
pub mod view;
pub mod view_facts;
pub mod view_gallery;
pub mod view_images;
pub mod view_meta;
pub mod view_parts;
pub mod view_rows;
pub mod view_tech;
#[cfg(test)]
mod view_tests;
pub mod watch_state;
