//! Domaine `session` : qui est connecté, en direct ou par un serveur Tentacle.

pub use tentacle_core::session::{
    Provider, QuickConnectCode, QuickConnectState, SessionAnswer, SessionEvent, SessionIntent, SessionMode,
    SessionUser, SessionView,
};
