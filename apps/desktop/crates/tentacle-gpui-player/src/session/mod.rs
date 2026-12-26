//! La SÉANCE de lecture vue du bureau. Tout s'y décide au MOTEUR (`playback::session`) : le titre, le flux et ses
//! renégociations, les pistes, la qualité, le suivi de Jellyfin, la panne, les échecs, les passages, « Vous regardez
//! encore ? ». Ici, ses deux bouts et son image :
//!
//! - `watch.rs` : la séance d'un titre, une entité de GPUI — l'image de ce que le moteur en dit ;
//! - `obey.rs` : ses ordres joués par mpv ; `tell.rs` : ce que fait mpv, raconté au moteur ;
//! - `overlay.rs` : le bouton de saut et la carte de la suite ;
//! - `ahead.rs` : « Lire » visé, avant le clic ; `setup.rs` : ce que le bureau dit de lui ;
//! - `engine.rs` : les autres demandes de l'habillage (épisodes, vignettes, mots d'une piste) ;
//! - `pending.rs` : les derniers rapports, que la sortie de l'app attend.

pub(crate) mod ahead;
pub mod engine;
mod obey;
mod overlay;
mod pending;
mod setup;
mod tell;
mod watch;

pub use overlay::Overlay;
pub use pending::has_pending as has_pending_reports;
pub use watch::{SessionNews, WatchSession};

/// Une étape de l'ouverture dans la trace du lecteur (`TENTACLE_VIDEO_TRACE`) : le temps de chaque attente entre
/// l'arrivée sur la route et la première image (D-3). Inerte sans la trace.
fn step(name: &'static str) {
    crate::video::mpv::trace::line("open", || serde_json::json!({ "step": name }));
}
