//! Domaine `session` : qui est connecté, en direct ou par un serveur Tentacle.

pub use tentacle_core::session::{
    Provider, QuickConnectCode, QuickConnectState, SessionAnswer, SessionEvent, SessionIntent, SessionMode,
    SessionUser, SessionView,
};
// Ce qu'un tableau de bord d'administration demande à cet appareil : un geste du lecteur, un message.
pub use tentacle_core::session::{AdminMessage as SessionAdminMessage, RemoteGesture as SessionRemoteGesture};
// L'adresse d'un serveur DITE à l'écran (H-16) : hôte et chemin, sans protocole — la règle du moteur,
// la même partout où l'on dit à quel serveur on est relié.
pub use tentacle_core::session::server_address_label;
