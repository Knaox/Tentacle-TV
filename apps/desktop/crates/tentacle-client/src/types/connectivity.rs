//! Domaine `connectivity` : la connectivité de l'application.

pub use tentacle_core::connectivity::retry::RetryPhase;
pub use tentacle_core::connectivity::view::ConnectivityView;
pub use tentacle_core::connectivity::{ConnectivityAnswer, ConnectivityEvent, ConnectivityIntent};
pub use tentacle_core::library::health::connectivity::{ConnectivityCase, ConnectivityCopy};
pub use tentacle_core::library::health::migration::{
    MigrationView as DatabaseMigrationView, MigrationWords as DatabaseMigrationWords,
};
pub use tentacle_core::offline::rules::connectivity::{OfflineConnectivityState, OfflineLinkQuality, OfflineReason};
