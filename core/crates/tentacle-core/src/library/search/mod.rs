//! LA RECHERCHE — comparer une saisie à des titres (`text`), et la
//! décomposition Unicode dont elle a besoin (`nfd`).

pub mod browse_screen;
pub mod direct;
pub mod direct_facets;
pub mod door;
pub mod found;
pub mod fuzzy;
#[cfg(test)]
mod fuzzy_tests;
pub mod highlight;
pub mod history;
pub mod nfd;
pub mod omnibox;
pub mod omnibox_beyond;
#[cfg(test)]
mod omnibox_beyond_tests;
pub mod omnibox_lines;
#[cfg(test)]
mod omnibox_tests;
pub mod queries;
pub mod query_door;
pub mod remote_titles;
pub mod screen;
pub mod search_labels;
#[cfg(test)]
mod search_tests;
pub mod shape;
#[cfg(test)]
mod tests;
pub mod text;
pub mod title_index;
pub mod view;
