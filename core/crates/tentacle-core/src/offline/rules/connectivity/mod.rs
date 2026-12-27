//! La CONNECTIVITÉ vue par le hors ligne : joignabilité, cause, qualité du lien, « Wi-Fi seulement ».

mod machine;
mod network_link;
mod reducer;
mod transfer_gate;
mod wifi_only;

pub use machine::{
    INITIAL_HYSTERESIS, LATENCY_HYSTERESIS, OfflineConnectivityState, OfflineHysteresisConfig, OfflineHysteresisState,
    OfflineLinkQuality, OfflineProbeOutcome, SLOW_LINK_MS, apply_link_lost, apply_probe_result, derive_link_quality,
    derive_state,
};
pub use network_link::{OfflineNetworkLinkState, OfflineNetworkType, is_link_lost, map_network_type};
pub use reducer::{
    INITIAL_CONNECTIVITY_CORE, OfflineConnectivityCore, OfflineProbeApplied, OfflineProbeMeasure, OfflineReason,
    apply_probe, is_device_side_reason,
};
pub use transfer_gate::{
    GateMove, GateTerms, OfflineDeviceFacts, OfflineSystem, OfflineTransferWait, TransferGate, transfer_gate,
};
pub use wifi_only::{OfflineWifiOnlyAction, OfflineWifiOnlyContext, prefer_default_network, wifi_only_action};

#[cfg(test)]
mod tests;
