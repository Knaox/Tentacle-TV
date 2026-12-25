//! La VIDÉO du bureau : libmpv, la vidéo SOUS la vue de GPUI dans la même fenêtre (`surface/`).
//!
//! - `mpv/` : la liaison à libmpv (déclarée à la main, asynchrone, un fil d'évènements) ;
//! - `surface/` : là où mpv dessine, par OS ;
//! - `host.rs` : ce que la fenêtre prête au lecteur (ancre native, cœur de mpv) ; `gpu_choice.rs`
//!   (Linux) : la carte de la page, que mpv reprend ;
//! - `options.rs` : les options d'un cœur de mpv (décodage matériel, réserve, reprise) ; `reserve.rs` :
//!   le budget d'octets de la réserve ; `disk_reserve.rs` : la réserve sur disque (dix minutes d'avance
//!   sans reprendre de mémoire), `disk_free.rs` : la place libre du disque du cache ;
//! - `inner.rs` : l'état du lecteur et les évènements de mpv ; `player.rs` : l'entité et ses gestes ;
//! - `load.rs`, `translate.rs` : ouverture et propriétés, PURS (testés sans mpv) ;
//! - `diagnose.rs` : la trace vue de l'interface et le verdict HDR (le couple source / sortie) ;
//! - `driver_lock.rs` : le périphérique du film ne naît ni ne meurt pendant un mouvement (NVIDIA) ;
//! - `lull.rs` (Linux) : la fenêtre de l'incrustation naît et meurt entre deux images du film (NVIDIA) ;
//! - `slot.rs` : la place de la vidéo dans l'arbre de GPUI.

pub mod diagnose;
mod disk_free;
mod disk_reserve;
pub(crate) mod driver_lock;
mod ending;
#[cfg(target_os = "linux")]
pub(crate) mod gpu_choice;
mod host;
mod inner;
/// Linux, vidéo peinte par GPUI (X11) : son PiP, une carte dans la page.
#[cfg(target_os = "linux")]
mod inpage_pip;
mod load;
#[cfg(target_os = "linux")]
mod lull;
pub mod mpv;
mod options;
mod parting;
mod pip_cover;
mod pip_link;
#[cfg(target_os = "linux")]
mod pip_linux;
mod pip_motion;
mod pip_state;
/// Bancs : la trace du mouvement du PiP (vide hors de la fonction `bench`).
pub mod pip_trace;
/// Windows : l'envol de l'image entre le lecteur et la fenêtre PiP.
#[cfg(windows)]
mod pip_win_flight;
mod player;
mod reserve;
mod slot;
mod subtitles;
pub mod surface;
#[cfg(test)]
mod tests;
mod translate;
#[cfg(target_os = "macos")]
mod vulkan_driver;
/// Ce que la première lecture ne paie qu'une fois, d'avance.
pub(crate) mod warm;

pub use host::SurfaceHost;
pub use load::{RESERVE_OPTION, open_options, reserve_options};
pub(crate) use load::{Step as LoadStep, steps as load_steps};
pub use options::init_options;
pub use player::Player;
pub use slot::video_slot;

/// À appeler AVANT la première fenêtre : macOS — le pilote Vulkan est celui du paquet ; Linux — les
/// gros blocs de mpv et de FFmpeg hors des tas de glibc (`mpv/heaps.rs`).
pub fn prepare_platform() {
    #[cfg(target_os = "macos")]
    vulkan_driver::pin_bundled();
    mpv::heaps::tune();
}
