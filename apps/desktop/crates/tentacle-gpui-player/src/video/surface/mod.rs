//! La surface vidéo native, par OS : là où mpv dessine, rangée SOUS la vue de GPUI dans la MÊME
//! fenêtre. macOS : notre `CAMetalLayer` dans une vue à nous, sous celle de GPUI (`macos.rs`) ;
//! sur Mac INTEL, une `CAOpenGLLayer` à la même place (`macos_gl.rs` : sa libmpv n'a pas Vulkan).
//! Windows : la chaîne de mpv sur une seconde cible DirectComposition, « en dessous » de celle de
//! GPUI (`windows.rs`). Linux, Wayland : une sous-surface SOUS celle de la fenêtre, où mpv dessine
//! par le contexte `wlhostvk` de la libmpv du fork (`linux_wayland.rs`) ; X11 (et une libmpv sans
//! `wlhostvk`) : l'image de l'API de rendu de mpv, PEINTE par GPUI à la place de la vidéo
//! (`linux_render.rs`).
//! Tous les appels : fil de l'interface.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_anchor;
#[cfg(windows)]
mod windows_device;
#[cfg(windows)]
mod windows_flight;
#[cfg(windows)]
mod windows_pose;
#[cfg(windows)]
pub use windows::WinSurface;
#[cfg(windows)]
pub use windows_anchor::WindowAnchor;
#[cfg(windows)]
pub(crate) use windows_device::warm_device;

#[cfg(target_os = "linux")]
mod linux_render;
#[cfg(target_os = "linux")]
mod linux_wayland;
#[cfg(target_os = "linux")]
pub use linux_render::RenderSurface;
#[cfg(target_os = "linux")]
pub use linux_wayland::{PipHost, WaylandSurface, WindowAnchor};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_anchor;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
mod macos_gl;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
mod macos_gl_layer;
#[cfg(target_os = "macos")]
mod macos_layer;

#[cfg(target_os = "macos")]
pub use macos::{HostView, MacSurface};
#[cfg(target_os = "macos")]
pub use macos_anchor::WindowAnchor;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub use macos_gl::MacGlSurface;
#[cfg(target_os = "macos")]
pub use macos_layer::{LayerCounters, last_color_state, layer_counters, mark_load};

/// Bancs : ce que la couche vidéo a présenté depuis le dernier `loadfile`. Hors macOS, la chaîne de
/// mpv présente elle-même et rien n'est compté ici : des zéros (le banc du lecteur le dit tel quel).
#[cfg(not(target_os = "macos"))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerCounters {
    pub first_acquire_ms: f64,
    pub first_present_ms: f64,
    pub presented: u64,
    pub not_presented: u64,
}

#[cfg(not(target_os = "macos"))]
pub fn layer_counters() -> LayerCounters {
    LayerCounters::default()
}

/// Un cadre en points, origine en HAUT à gauche de la zone de contenu (le repère de GPUI).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectPt {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl From<gpui::Bounds<gpui::Pixels>> for RectPt {
    fn from(b: gpui::Bounds<gpui::Pixels>) -> Self {
        Self {
            x: f64::from(f32::from(b.origin.x)),
            y: f64::from(f32::from(b.origin.y)),
            width: f64::from(f32::from(b.size.width)),
            height: f64::from(f32::from(b.size.height)),
        }
    }
}

/// Wayland : la vidéo tenue VISIBLE, par-dessus la page, le temps de changer de fenêtre — la page
/// quittée (ou retrouvée) se dessine une ou deux images avant (ou après) la fenêtre PiP : sans cela
/// l'image disparaît le temps d'un clignement.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// Elle part vers le PiP : tenue jusqu'à ce qu'elle soit prêtée.
    Leaving,
    /// Elle en revient : tenue jusqu'à ce que la page du lecteur se redessine (`Seen`).
    Returning,
    /// La page du lecteur vient de se dessiner : une vidéo qui revenait reprend sa place, dessous.
    Seen,
    /// Plus rien à tenir (le PiP est fermé, ou la page du lecteur n'est jamais revenue).
    Release,
}

/// L'état de la surface tel que le système la voit (preuve HDR des bancs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceColorState {
    pub colorspace: String,
    pub pixel_format: String,
    pub wants_edr: bool,
    pub has_edr_metadata: bool,
}

pub trait VideoSurface {
    fn show(&mut self);
    fn hide(&mut self);
    /// Pose la surface à ce cadre ; la taille en pixels de la sortie de mpv suit.
    fn place(&mut self, frame: RectPt);
    /// Taille en pixels du cadre courant (= la chaîne de mpv).
    fn pixel_size(&self) -> (u32, u32);
    /// Options de mpv posées à l'attache, AVANT `vo` (contexte, `wid`, taille…).
    fn attach_options(&self) -> Vec<(String, String)>;
    /// L'option qui porte la taille en pixels, suivie à chaque changement.
    fn size_option(&self) -> &'static str;
    /// Bancs : l'état de couleur de la surface (preuve HDR).
    fn color_state(&self) -> SurfaceColorState {
        SurfaceColorState::default()
    }
    /// Bancs : le cadre RÉEL de la surface, repère de GPUI (à comparer à la place demandée).
    fn frame(&self) -> Option<RectPt> {
        None
    }
    /// Bancs : marge EDR de l'écran de la fenêtre (maintenant, potentiel).
    fn edr_headroom(&self) -> Option<(f64, f64)> {
        None
    }
    /// PiP : la surface PASSE dans la vue native `host` (macOS : une `NSView*`) et la remplit ;
    /// rend la nouvelle taille en pixels. `None` : cet OS ne sait pas prêter sa surface.
    fn lend(&mut self, _host: *const std::ffi::c_void) -> Option<(u32, u32)> {
        None
    }
    /// La surface prêtée suit la taille de sa vue d'accueil (fenêtre PiP redimensionnée).
    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        None
    }
    /// PiP : le changement de taille de la surface prêtée est POSÉ. Wayland : la sous-surface,
    /// synchrone le temps du changement (appliquée avec le dépôt de sa fenêtre), redevient libre.
    fn settle_lent(&mut self) {}
    /// PiP (Wayland) : une image de l'ENVOL de la surface prêtée — ce cadre, dans le repère de la
    /// fenêtre PiP (elle peut en déborder), appliqué avec le dépôt suivant de cette fenêtre.
    #[cfg(target_os = "linux")]
    fn fly_lent(&mut self, _rect: RectPt) {}
    /// La surface revient dans la fenêtre principale (sa place sera reposée par `place`).
    fn reclaim(&mut self) {}
    /// Wayland : la surface tenue (ou rendue) VISIBLE par-dessus la page, le temps de changer de
    /// fenêtre (`Hold`).
    #[cfg(target_os = "linux")]
    fn hold(&mut self, _hold: Hold) {}
    /// Wayland : le cadre vient-il de changer avec la fenêtre (redimensionnée) — la surface,
    /// synchrone le temps que l'image de la fenêtre l'emporte, attend-elle d'être rendue libre ?
    #[cfg(target_os = "linux")]
    fn frame_held(&self) -> bool {
        false
    }
    /// Wayland : l'image de la fenêtre est partie, la surface redevient libre (`slot.rs`).
    #[cfg(target_os = "linux")]
    fn release_frame(&mut self) {}
    /// Wayland, PiP ancré : la fenêtre de l'application dépose TOUT DE SUITE (sans tampon neuf) —
    /// ce qui attend sur la vidéo prêtée (tampon de mpv, cadre, place) s'applique maintenant.
    #[cfg(target_os = "linux")]
    fn commit_host(&mut self) {}
    /// Windows : la surface elle-même (l'envol et la pose du PiP, `pip_win_flight.rs`).
    #[cfg(windows)]
    fn windows(&mut self) -> Option<&mut WinSurface> {
        None
    }
    /// Windows : mpv crée SA chaîne d'échange, que la surface affiche.
    fn wants_swapchain(&self) -> bool {
        false
    }
    fn set_swapchain(&mut self, _address: i64) {}
    /// Après chaque (re)configuration de la sortie (`file-loaded`, `video-reconfig`).
    fn reconfigured(&mut self, _core: &super::mpv::MpvCore) {}
    /// La surface prend le cœur pour y créer son contexte de rendu, AVANT la sortie.
    fn attach_core(&mut self, _core: &super::mpv::MpvCore) -> bool {
        true
    }
    /// Le cœur va être détruit : la surface rend AVANT ce qu'elle y a créé (Mac Intel : le rendu
    /// OpenGL de mpv — `render.h` : libéré après le cœur, comportement indéfini).
    fn release_core(&mut self) {}
    /// Le cœur va être détruit (hors du fil de l'interface) : ce qui doit lui SURVIVRE, rendu
    /// après sa destruction (Linux : la `wl_surface` de son contexte Vulkan). La surface n'est
    /// plus montrée ensuite.
    fn outlive_core(&mut self) -> Option<Box<dyn Send>> {
        None
    }
    /// La sortie vidéo de mpv pour cette surface.
    fn video_output(&self) -> &'static str {
        "gpu-next"
    }
    /// Linux, X11 : l'image de mpv PEINTE par GPUI dans le cadre de la place (`video_slot`, à sa
    /// peinture). Ailleurs, la surface est native, sous la vue : rien à peindre.
    fn paint(&mut self, _bounds: gpui::Bounds<gpui::Pixels>, _window: &mut gpui::Window, _cx: &mut gpui::App) {}
    /// Diagnostic : ce qui rend l'image peinte par GPUI, ses images rendues et peintes (X11).
    fn renderer(&self) -> Option<(&str, u64, u64)> {
        None
    }
}
