//! Domaine `offline` : garder hors ligne.

pub use tentacle_core::offline::{OfflineAnswer, OfflineEvent, OfflineIntent};

// Garder hors ligne et lire un titre gardé (écrans : tentacle-screens-lecture).
pub use tentacle_core::offline::engine::listing::OfflineListEntry;
pub use tentacle_core::offline::engine::local_playback::{OfflineLocalSource, OfflineLocalSubtitleFile};
pub use tentacle_core::offline::engine::rows::{OfflineFile, OfflineStatus};
pub use tentacle_core::offline::intents::engine::{OfflineEngineAnswer, OfflineEngineIntent};
pub use tentacle_core::offline::intents::keep::{OfflineKeepAnswer, OfflineKeepIntent};
// ── apercus : garder un titre de la bibliothèque (film, épisode, saison, série).
pub use tentacle_core::offline::intents::local::{OfflineLocalAnswer, OfflineLocalIntent, OfflineLocalSettled};
pub use tentacle_core::offline::intents::title::{
    OfflineTitleAnswer, OfflineTitleIntent, OfflineTitleKept, OfflineTitlePlan,
};
// Le catalogue de l'appareil (bureau GPUI : `/on-device`, `/offline/*`).
pub use tentacle_core::offline::intents::catalog::{
    OfflineCatalogAnswer, OfflineCatalogIntent, OfflineGroupedEntries, OfflineHighlight,
};
pub use tentacle_core::offline::rules::catalog::{
    DeviceIndex, DeviceItemState, KeepButtonLook, KeptLine, OfflineCatalogEntry, OfflineGroups, OfflineSeasonGroup,
    OfflineSeriesGroup, RemovalTarget, files_to_remove, keep_button_look, keep_offered, kept_line, kept_order,
    kept_series, removal_count,
};
// La resynchronisation des lectures hors ligne au retour du réseau (bureau GPUI : `offline_mode`).
pub use tentacle_core::offline::intents::sync::{OfflineSyncAnswer, OfflineSyncIntent};
pub use tentacle_core::offline::runtime::resync::OfflineSyncScope;
// « Qui regarde ? » sans serveur : ses sorties (`pickerUnreachableExits`, bureau GPUI : `profiles/unreachable.rs`).
pub use tentacle_core::offline::intents::rights::{OfflineRightsAnswer, OfflineRightsIntent};
pub use tentacle_core::offline::rights::{
    OfflineKeepRight, OfflinePickerUnreachableExits, OfflinePickerUnreachableInput,
};
