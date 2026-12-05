//! Le CATALOGUE local : ce que l'appareil garde, regroupé, résumé, sélectionné, mis en avant.

mod device_index;
mod entry;
mod keep_button;
mod kept_rows;
mod local_episode_nav;
mod offline_groups;
mod offline_highlights;
mod offline_overview;
mod queue_lot;
mod removal;
mod season_key;
mod selection;

pub use device_index::{DeviceIndex, DeviceItemState, keep_offered};
pub use entry::OfflineCatalogEntry;
pub use keep_button::{KeepButtonLook, keep_button_look};
pub use kept_rows::{KeptLine, kept_line, kept_order, kept_series};
pub use local_episode_nav::{OfflineEpisodeItem, OfflineLocalEpisodeNavigation, find_adjacent_local_episodes};
pub use offline_groups::{
    OfflineGroups, OfflineSeasonGroup, OfflineSeasonLabel, OfflineSeriesGroup, OfflineWatchState, by_episode_number,
    group_offline_entries, group_seasons_by_series, group_watch_state, season_group_matches, season_key_of,
    season_label, series_group_matches, series_key_of, series_key_of_entry, watch_state_of,
};
pub use offline_highlights::{
    OfflineResumeSnapshot, is_in_progress, pick_hero_entries, pick_next_up_entries, pick_resume_entries,
    pick_resume_entries_since, pick_series_play_target, remaining_ticks,
};
pub use offline_overview::{
    OfflineLiveReading, OfflineOverview, OfflineOverviewEntry, ready_bytes_of, summarize_offline,
};
pub use queue_lot::{OfflineQueueLot, OfflineQueueLotProgress, OfflineQueueLotStep, advance_queue_lot};
pub use removal::{RemovalTarget, files_to_remove, removal_count, removal_offered};
pub use season_key::{OfflineSeasonKeyEpisode, season_key};
pub use selection::{OfflineSelectionState, prune_selection, selection_state, toggle_all_selection, toggle_selection};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_groups;
#[cfg(test)]
mod tests_kept;
