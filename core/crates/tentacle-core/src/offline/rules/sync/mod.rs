//! La SYNCHRONISATION avec le serveur : les droits de mise de côté, et ce qui
//! repart vers Jellyfin après une lecture hors ligne.

mod capabilities;
mod report_body;

pub use capabilities::{DEFAULT_LIGHT_PRESETS, OfflineDownloadCapabilities, no_capabilities, parse_capabilities};
pub use report_body::{
    OfflineDrainOutcome, OfflineReportBody, OfflineReportFacts, OfflineReportRequest, OfflineServerLastPlayed,
    drain_outcome, report_body, report_request, server_is_newer,
};

#[cfg(test)]
mod tests;
