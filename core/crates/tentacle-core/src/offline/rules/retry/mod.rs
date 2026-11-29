//! Les RELANCES et la RETENUE : une coupure réseau se relance seule, un
//! serveur qui prépare dit quand revenir, et la plateforme reste tenue tant
//! qu'une relance est programmée.

mod engine_hold;
mod network_retry;
mod prepare_phase;
mod retry_after;

pub use engine_hold::{IDLE_HOLD, OfflineHoldState, OfflineHoldTracker};
pub use network_retry::{NETWORK_RETRY_DELAYS_MS, OfflineAttemptEnd, OfflineNetworkRetryLadder, network_retry_delay};
pub use prepare_phase::{
    PREPARE_PHASE, enters_prepare, leaves_prepare, prepare_response_leaves, prepared_by_server, settle_keeps_prepare,
};
pub use retry_after::{server_wait_ms, server_wait_ms_in_zone};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_prepare;
