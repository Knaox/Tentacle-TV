//! L'image dans l'image : la couche vidéo est PRÊTÉE à une fenêtre, jamais recréée — mpv n'en sait
//! rien, la lecture et le HDR sont gardés. La fenêtre PiP est une fenêtre GPUI (`view.rs`) : le
//! cadre (`bezel.rs`) et les boutons de la référence (`overlay.rs`, `PipControls.tsx`), la vidéo
//! rangée sous sa vue (`macos_host.rs`). macOS : ANCRÉE, une fenêtre fille de la fenêtre
//! principale, portée dans la zone de sa page (`macos_docking.rs`, `macos_docked.rs`), et sa
//! place (`macos_window.rs`). Windows : la couche
//! DirectComposition prêtée à la fenêtre PiP (`windows_window.rs`, `windows_hooks.rs`). Linux
//! (Wayland) : ANCRÉE, une carte dans la fenêtre de l'application, qui la suit et s'y déplace
//! (`linux_docked.rs`, `docked.rs`) ; flottante, une fenêtre en SUPERPOSITION dans un coin de
//! l'écran (`linux_window.rs`). Les règles
//! de placement, de cadre et de mouvement sont PURES (`rules.rs`, `geometry.rs`), comme le TIRAGE
//! d'un bord (`resize.rs` : le ratio, les bornes, le coin d'en face immobile) ; la largeur choisie
//! est retenue sur l'appareil (`remembered.rs`).

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub mod cover;
pub mod geometry;
pub mod remembered;
#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
pub mod resize;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub mod rules;

mod bezel;
mod loading;
mod overlay;
mod view;
mod view_buttons;
#[cfg(target_os = "linux")]
mod view_carry;
#[cfg(target_os = "macos")]
mod view_hand;
mod view_input;
#[cfg(target_os = "linux")]
mod view_pull;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod docked;
#[cfg(target_os = "linux")]
pub mod flight;
/// Linux, vidéo peinte par GPUI (X11) : le PiP est une carte dans la page (`inpage.rs`).
#[cfg(target_os = "linux")]
pub mod inpage;
#[cfg(target_os = "linux")]
mod linux_flight;
#[cfg(target_os = "linux")]
mod linux_window;
#[cfg(all(target_os = "macos", feature = "bench"))]
mod macos_bench;
#[cfg(target_os = "macos")]
mod macos_docked;
#[cfg(target_os = "macos")]
mod macos_docking;
#[cfg(target_os = "macos")]
mod macos_geometry;
#[cfg(target_os = "macos")]
mod macos_host;
#[cfg(target_os = "macos")]
mod macos_observe;
#[cfg(target_os = "macos")]
mod macos_ops;
#[cfg(target_os = "macos")]
mod macos_window;
#[cfg(windows)]
mod windows_geometry;
#[cfg(windows)]
mod windows_hooks;
#[cfg(windows)]
mod windows_ops;
#[cfg(windows)]
mod windows_window;

#[cfg(target_os = "linux")]
pub(crate) use linux_flight::{AfterFlight, Flight, Swap, same_shape};
#[cfg(target_os = "linux")]
pub(crate) use linux_window::{Corner, PipWindow, window_size as linux_window_size};
#[cfg(all(target_os = "macos", feature = "bench"))]
pub(crate) use macos_bench::{main_behind, reframe_main};
#[cfg(target_os = "macos")]
pub(crate) use macos_geometry::player_picture;
#[cfg(all(target_os = "macos", feature = "bench"))]
pub(crate) use macos_geometry::set_fake_pointer;
#[cfg(target_os = "macos")]
pub(crate) use macos_window::{PipStart, PipWindow};
pub use view::PipView;
#[cfg(windows)]
pub(crate) use windows_geometry::player_picture;
#[cfg(windows)]
pub(crate) use windows_window::{PipStart, PipWindow};

/// Ce que l'utilisateur demande depuis le PiP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PipAction {
    /// « Revenir au lecteur » (bouton, double clic).
    Restore,
    TogglePlay,
    Close,
    /// Reculer de 10 s, avancer de 30 s.
    Skip(i32),
    /// Épingler dans le coin de l'application (`true`) ou détacher.
    SetDocked(bool),
}

/// Ce que la fenêtre PiP dit au lecteur, par son canal (jamais un appel direct).
#[derive(Clone, Copy, Debug)]
pub(crate) enum PipSignal {
    Action(PipAction),
    /// Un cran de molette : le facteur de taille (`geometry::wheel_factor`).
    Wheel(f64),
    /// La fenêtre a changé de taille : la sortie de mpv suit.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    Resized,
    /// Linux : un glisser de la fenêtre, de `(dx, dy)` points, lâché — vers un autre coin, la
    /// fenêtre y est rouverte (une fenêtre en superposition ne se déplace pas).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Dragged(f64, f64),
    /// Ancrée (Linux, macOS) : la main PORTE la carte dans la fenêtre de l'application — le coin
    /// haut-gauche qu'elle demande, en points (Linux : repère de la fenêtre ; macOS : de l'écran).
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
    Carry(f64, f64),
    /// Ancrée (Linux, macOS) : la carte est lâchée — sa place est retenue.
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
    Dropped,
    /// Linux, macOS : la main TIRE un bord — la taille de FENÊTRE qu'elle demande (points) et la
    /// dimension qui mène ; le lecteur y applique le ratio et les bornes (`resize.rs`).
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
    Pull {
        lead: resize::Lead,
        width: f64,
        height: f64,
    },
    /// Un bord tiré est lâché (Linux, macOS : la poignée ; Windows : les bords du système) : la
    /// largeur choisie est retenue.
    ResizeEnded,
    /// macOS : la fenêtre PiP a changé de place — ses bords tirables peuvent changer.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Moved,
    /// Le pointeur ENTRE dans la fenêtre PiP : la page dessous lâche son survol (L-2, `cover.rs`).
    PointerIn,
    /// Linux : le compositeur a posé la fenêtre à cette taille (points), sur un écran à cette
    /// échelle ; l'image la suit.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Configured(f64, f64, f64),
}

/// Ce que la fenêtre PiP montre de la lecture, POUSSÉ par le lecteur à chaque changement.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PipSnapshot {
    pub paused: bool,
    /// Position et durée, en secondes.
    pub position: f64,
    pub duration: f64,
    /// Une lecture se charge : ni lecture, ni sauts, ni temps.
    pub loading: bool,
}

impl PipSnapshot {
    pub fn of(state: &crate::contract::PlayerState) -> Self {
        Self {
            paused: state.paused,
            position: state.position_seconds.unwrap_or(0.0),
            duration: state.duration_seconds.unwrap_or(0.0),
            loading: !state.started || matches!(state.phase, crate::contract::PlayerPhase::Loading),
        }
    }
}

/// Ce que la fenêtre PiP montre du titre en lecture (les libellés des boutons viennent de
/// l'interface, `player:pip.*`).
#[derive(Clone, Debug, Default)]
pub struct PipLabels {
    pub title: String,
}
