//! Les TYPES du moteur que l'interface lit, réexportés domaine par domaine.
//!
//! Un fichier par domaine, une ligne `pub use` par type : une zone qui a
//! besoin d'un modèle de plus (une carte, une rangée) ajoute SA ligne, en fin
//! de bloc, dans le fichier de son domaine. Jamais une fonction ni un module
//! entier : une règle du moteur ne s'appelle pas depuis une vue (N1).

mod accounts;
mod admin;
mod capabilities;
mod colors;
mod community;
mod connect;
mod connectivity;
mod discovery;
mod door;
mod extensions;
mod family;
mod freshness;
mod library;
mod octave;
mod offline;
mod playback;
mod rapid;
mod session;
mod setup;
mod text;
mod watch_together;
// Les mises à jour du bureau (session `maj`).
mod app_update;

pub use accounts::*;
pub use admin::*;
pub use app_update::*;
pub use capabilities::*;
pub use colors::*;
pub use community::*;
pub use connect::*;
pub use connectivity::*;
pub use discovery::*;
pub use door::*;
pub use extensions::*;
pub use family::*;
pub use freshness::*;
pub use library::*;
pub use octave::*;
pub use offline::*;
pub use playback::*;
pub use rapid::*;
pub use session::*;
pub use setup::*;
pub use text::*;
pub use watch_together::*;
