//! La SYNCHRONISATION avec le serveur : les droits de mise de côté, ce qui
//! repart vers Jellyfin après une lecture hors ligne, et quand (`local_live`).

mod capabilities;
mod local_live;
mod report_body;

pub use capabilities::{DEFAULT_LIGHT_PRESETS, OfflineDownloadCapabilities, no_capabilities, parse_capabilities};
pub use local_live::{RESYNC_DEBOUNCE_MS, ResyncFacts, ResyncTrigger, live_stop_settles_queue};
pub use report_body::{
    OfflineDrainOutcome, OfflineReportBody, OfflineReportFacts, OfflineReportRequest, OfflineServerLastPlayed,
    drain_outcome, report_body, report_request, server_is_newer,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_local_live;
