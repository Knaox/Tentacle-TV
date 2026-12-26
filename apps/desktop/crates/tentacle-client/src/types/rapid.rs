//! La connexion rapide vers un serveur Tentacle (`rapid`) : détection, code, validation.

pub use tentacle_core::session::rapid::{
    RAPID_QR_QUIET_ZONE, RapidAnswer, RapidApproval, RapidCode, RapidEntry, RapidEvent, RapidIntent, RapidInvite,
    RapidInviting, RapidJoined, RapidLink, RapidLookup, RapidQr, RapidRequest, RapidScan, RapidServer, RapidServers,
    RapidSession, RapidSettings, RapidState, RapidSwitches, RapidVia, RapidWays,
};
