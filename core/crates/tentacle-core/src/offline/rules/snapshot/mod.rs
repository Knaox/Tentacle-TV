//! Le SNAPSHOT d'un titre gardé : ce qu'on lit de ses fichiers `meta/<itemId>/…`.

mod episode_numbers;
mod segments;

pub use episode_numbers::{OfflineEpisodeNumbers, episode_numbers_of, item_json_rel_path};
pub use segments::{analysis_pending, plausible_contract, segments_need_refresh, segments_rel_path, segments_url};

#[cfg(test)]
mod tests;
