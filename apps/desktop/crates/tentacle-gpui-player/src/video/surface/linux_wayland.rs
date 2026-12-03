//! Linux, Wayland : la sortie de mpv dans une SOUS-SURFACE placée SOUS la surface de la fenêtre
//! (celle où GPUI dessine la page), désynchronisée, sans saisie, mise à l'échelle par `wp_viewport`.
//! mpv y dessine par le contexte `wlhostvk` de la libmpv du fork (correctif
//! `packaging/deps/mpv-patches-linux/0004` : `--wid` = `struct mpv_wlhost_target*`). La page laisse
//! voir la vidéo là où elle ne peint rien (`Chrome::Stage`) : la fenêtre est ouverte en
//! `WindowBackgroundAppearance::Transparent` (sinon GPUI déclare sa surface opaque et la
//! sous-surface disparaît). Repris du bureau Rust d'avant (`Tentacle-Coeur`, `linux_wayland.rs`,
//! prouvé en conteneur). L'aide Wayland du processus : `helper.rs` ; le prêt au PiP : `lend.rs`.
//!
//! La sous-surface et sa `wl_surface` (`Parts`) SURVIVENT au cœur de mpv (`outlive_core`), dont le
//! contexte Vulkan la tient.

mod helper;
mod lend;

use std::ffi::c_void;
use std::ptr::NonNull;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use wayland_backend::client::ObjectId;
use wayland_client::protocol::{wl_subsurface, wl_surface};
use wayland_client::{Connection, Proxy};
use wayland_protocols::wp::viewporter::client::wp_viewport;

pub use lend::PipHost;

use self::helper::{drain, with_helper};
use super::{RectPt, VideoSurface};

/// Doit rester identique à `struct mpv_wlhost_target` du correctif 0004 (version 1).
#[repr(C)]
struct WlhostTarget {
    magic: u32,
    version: u32,
    display: *mut c_void,
    surface: *mut c_void,
}

/// La fenêtre de GPUI sous Wayland : son affichage, sa `wl_surface` et son échelle.
#[derive(Clone, Copy)]
pub struct WindowAnchor {
    display: NonNull<c_void>,
    surface: NonNull<c_void>,
    scale: f64,
}

impl WindowAnchor {
    /// `None` hors Wayland : GPUI sous X11 n'a pas encore de vidéo.
    pub fn of(window: &gpui::Window) -> Option<Self> {
        let RawWindowHandle::Wayland(w) = HasWindowHandle::window_handle(window).ok()?.as_raw() else {
            eprintln!("[lecteur] fenêtre X11 : la vidéo n'y est pas encore prise en charge (Wayland seulement)");
            return None;
        };
        let RawDisplayHandle::Wayland(d) = HasDisplayHandle::display_handle(window).ok()?.as_raw() else {
            return None;
        };
        Some(Self {
            display: d.display,
            surface: w.surface,
            scale: f64::from(window.scale_factor()),
        })
    }

    /// La `wl_surface` de la fenêtre (le PiP y reçoit la vidéo prêtée).
    pub(crate) fn surface(&self) -> NonNull<c_void> {
        self.surface
    }

    pub(crate) fn scale(&self) -> f64 {
        self.scale
    }

    /// Le compositeur sait-il les fenêtres en SUPERPOSITION (`zwlr_layer_shell_v1`) ? Le PiP
    /// en a besoin : KDE et wlroots oui, GNOME non.
    pub(crate) fn layer_shell(&self) -> bool {
        with_helper(self.display, |h| Some(h.globals.layer_shell)).unwrap_or(false)
    }
}

/// Ce qui doit survivre au contexte Vulkan de mpv : la `wl_surface` où il dessine.
struct Parts {
    conn: Connection,
    child: wl_surface::WlSurface,
    sub: Option<wl_subsurface::WlSubsurface>,
    viewport: Option<wp_viewport::WpViewport>,
    /// Lue par mpv à la naissance de sa sortie (`--wid`).
    target: Box<WlhostTarget>,
}

// SAFETY : les objets Wayland et la connexion sont sûrs entre fils (libwayland) ; `target` n'est
// qu'une donnée lue par mpv. `Parts` part au fil qui détruit le cœur, puis y meurt.
unsafe impl Send for Parts {}

impl Drop for Parts {
    fn drop(&mut self) {
        if let Some(v) = self.viewport.take() {
            v.destroy();
        }
        if let Some(sub) = self.sub.take() {
            sub.destroy();
        }
        self.child.destroy();
        let _ = self.conn.flush();
    }
}

pub struct WaylandSurface {
    display: NonNull<c_void>,
    /// `None` une fois confiées au cœur qui s'en va (`outlive_core`) : la surface est inerte.
    parts: Option<Parts>,
    /// La `wl_surface` de la fenêtre principale, où la vidéo revient après le PiP.
    home: wl_surface::WlSurface,
    /// PiP : la fenêtre qui porte la vidéo (`PipHost`, vivant tant que le PiP l'est).
    lent: Option<*const PipHost>,
    /// Tenue visible PAR-DESSUS la page (`Hold` : elle change de fenêtre) — `until_seen` : jusqu'à
    /// ce que la page du lecteur se redessine ; `above` : ce qui est demandé au compositeur.
    raised: bool,
    until_seen: bool,
    above: bool,
    scale: f64,
    frame: RectPt,
    visible: bool,
    size: (u32, u32),
}

impl WaylandSurface {
    /// `None` sans `wl_subcompositor` (aucun compositeur Wayland courant n'en manque).
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let (parts, home) = with_helper(anchor.display, |h| {
            let qh = h.queue.handle();
            let (compositor, subcompositor) = (h.globals.compositor.clone()?, h.globals.subcompositor.clone()?);
            // SAFETY : la `wl_surface` de la fenêtre de GPUI, vivante tant que la fenêtre l'est (le
            // lecteur meurt avec elle).
            let parent_id =
                unsafe { ObjectId::from_ptr(wl_surface::WlSurface::interface(), anchor.surface.as_ptr().cast()) }
                    .ok()?;
            let parent = wl_surface::WlSurface::from_id(&h.conn, parent_id).ok()?;
            let child = compositor.create_surface(&qh, ());
            let sub = subcompositor.get_subsurface(&child, &parent, &qh, ());
            sub.set_desync(); // mpv présente sans attendre les images de la page
            sub.place_below(&parent);
            sub.set_position(-100_000, -100_000); // cachée tant que `show` ne l'a pas posée
            let none = compositor.create_region(&qh, ());
            child.set_input_region(Some(&none)); // clics et molette : à la page
            none.destroy();
            let viewport = h.globals.viewporter.as_ref().map(|v| v.get_viewport(&child, &qh, ()));
            child.commit();
            let _ = h.conn.flush();
            let target = Box::new(WlhostTarget {
                magic: 0x574c_4854, // « THLW »
                version: 1,
                display: anchor.display.as_ptr(),
                surface: child.id().as_ptr().cast(),
            });
            let parts = Parts {
                conn: h.conn.clone(),
                child,
                sub: Some(sub),
                viewport,
                target,
            };
            Some((parts, parent))
        })?;
        Some(Self {
            display: anchor.display,
            parts: Some(parts),
            home,
            lent: None,
            raised: false,
            until_seen: false,
            above: false,
            scale: anchor.scale,
            frame: RectPt::default(),
            visible: false,
            size: (0, 0),
        })
    }

    fn apply(&mut self) {
        if self.lent.is_some() {
            return; // prêtée : sa place et sa taille sont celles du PiP (`fit_lent`)
        }
        let f = self.frame;
        self.size = (
            ((f.width * self.scale).round() as u32).max(1),
            ((f.height * self.scale).round() as u32).max(1),
        );
        let Some(parts) = &self.parts else { return };
        let Some(sub) = &parts.sub else { return };
        // Cachée : posée hors de la fenêtre (une sous-surface n'a pas de « masquer »). La place
        // s'applique au prochain commit de la page (GPUI en fait un à chaque image).
        let (x, y) = if self.visible || self.raised {
            (f.x.round() as i32, f.y.round() as i32)
        } else {
            (-100_000, -100_000)
        };
        sub.set_position(x, y);
        lend::restack(sub, &self.home, self.raised, &mut self.above);
        let (w, h) = ((f.width.round() as i32).max(1), (f.height.round() as i32).max(1));
        match &parts.viewport {
            Some(v) => v.set_destination(w, h),
            None => parts.child.set_buffer_scale((self.scale.round() as i32).max(1)),
        }
        parts.child.commit();
        let _ = parts.conn.flush();
        drain(self.display);
    }
}

impl VideoSurface for WaylandSurface {
    fn show(&mut self) {
        self.visible = true;
        self.apply();
    }

    fn hide(&mut self) {
        self.visible = false;
        self.apply();
    }

    fn place(&mut self, frame: RectPt) {
        self.frame = frame;
        (self.raised, self.until_seen) = (false, false); // la page du lecteur : la vidéo dessous
        self.apply();
    }

    fn pixel_size(&self) -> (u32, u32) {
        self.size
    }

    fn attach_options(&self) -> Vec<(String, String)> {
        let Some(parts) = &self.parts else {
            return Vec::new();
        };
        let wid = (&*parts.target as *const WlhostTarget) as i64;
        // La carte de la page (`gpu_choice.rs`) : le contexte de mpv naît dessus.
        let card = crate::video::gpu_choice::mpv_device().map(|name| ("vulkan-device".to_owned(), name.to_owned()));
        let mut options = vec![
            (
                "wlhostvk-surface-size".into(),
                format!("{}x{}", self.size.0.max(2), self.size.1.max(2)),
            ),
            ("gpu-context".into(), "wlhostvk".into()),
            ("wid".into(), wid.to_string()),
        ];
        options.extend(card);
        options
    }

    fn size_option(&self) -> &'static str {
        "wlhostvk-surface-size"
    }

    /// Prêtée : la place de l'image dans le PiP (repère de sa fenêtre), comme sur macOS.
    fn frame(&self) -> Option<RectPt> {
        self.parts.as_ref()?;
        match self.lent {
            // SAFETY : voir `lend.rs` — le `PipHost` vit tant que la vidéo lui est prêtée.
            Some(host) => Some(unsafe { (*host).picture.get() }),
            None => self.visible.then_some(self.frame),
        }
    }

    /// PiP : `host` est le `PipHost` de la fenêtre PiP ; la vidéo y passe, à sa place.
    fn lend(&mut self, host: *const c_void) -> Option<(u32, u32)> {
        self.lend_to(host)
    }

    fn fit_lent(&mut self) -> Option<(u32, u32)> {
        self.fit_lent_now()
    }

    fn settle_lent(&mut self) {
        self.settle_lent_now();
    }

    fn fly_lent(&mut self, rect: RectPt) {
        self.put_lent(rect);
    }

    fn hold(&mut self, hold: super::Hold) {
        self.hold_now(hold);
    }

    fn reclaim(&mut self) {
        self.reclaim_home();
    }

    /// La sous-surface quitte la fenêtre tout de suite (son rôle est rendu : elle n'est plus
    /// montrée) ; sa `wl_surface` vit jusqu'à la fin de la destruction de mpv.
    fn outlive_core(&mut self) -> Option<Box<dyn Send>> {
        let mut parts = self.parts.take()?;
        if let Some(sub) = parts.sub.take() {
            sub.destroy();
            let _ = parts.conn.flush();
        }
        Some(Box::new(parts))
    }
}
