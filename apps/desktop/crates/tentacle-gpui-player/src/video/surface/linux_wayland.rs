//! Linux, Wayland : la sortie de mpv dans une SOUS-SURFACE placée SOUS la surface de la fenêtre
//! (celle où GPUI dessine la page), désynchronisée, sans saisie, mise à l'échelle par `wp_viewport`.
//! mpv y dessine par le contexte `wlhostvk` de la libmpv du fork (correctif
//! `packaging/deps/mpv-patches-linux/0004` : `--wid` = `struct mpv_wlhost_target*`). La page laisse
//! voir la vidéo là où elle ne peint rien (`Chrome::Stage`) : la fenêtre est ouverte en
//! `WindowBackgroundAppearance::Transparent` (sinon GPUI déclare sa surface opaque et la
//! sous-surface disparaît). Repris du bureau Rust d'avant (`Tentacle-Coeur`, `linux_wayland.rs`,
//! prouvé en conteneur), sans le PiP.
//!
//! Deux durées de vie : l'AIDE Wayland (connexion, file d'évènements, globales) vit tout le
//! processus sur le fil de l'interface — détruire une file à laquelle le registre reste attaché
//! ferait déposer ses évènements dans une file morte ; la sous-surface et sa `wl_surface`
//! (`Parts`) survivent au cœur de mpv (`outlive_core`), dont le contexte Vulkan la tient.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::NonNull;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use wayland_backend::client::{Backend, ObjectId};
use wayland_client::protocol::{wl_compositor, wl_region, wl_registry, wl_subcompositor, wl_subsurface, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};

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
}

#[derive(Default)]
struct Globals {
    compositor: Option<wl_compositor::WlCompositor>,
    subcompositor: Option<wl_subcompositor::WlSubcompositor>,
    viewporter: Option<wp_viewporter::WpViewporter>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for Globals {
    fn event(
        g: &mut Self,
        r: &wl_registry::WlRegistry,
        e: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = e
        {
            match interface.as_str() {
                "wl_compositor" => g.compositor = Some(r.bind(name, version.min(4), qh, ())),
                "wl_subcompositor" => g.subcompositor = Some(r.bind(name, 1, qh, ())),
                "wp_viewporter" => g.viewporter = Some(r.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}

delegate_noop!(Globals: ignore wl_compositor::WlCompositor);
delegate_noop!(Globals: ignore wl_subcompositor::WlSubcompositor);
delegate_noop!(Globals: ignore wl_subsurface::WlSubsurface);
delegate_noop!(Globals: ignore wl_surface::WlSurface);
delegate_noop!(Globals: ignore wl_region::WlRegion);
delegate_noop!(Globals: ignore wp_viewporter::WpViewporter);
delegate_noop!(Globals: ignore wp_viewport::WpViewport);

/// L'aide Wayland du processus, sur la connexion de GPUI (une seule : un seul affichage).
struct Helper {
    display: *mut c_void,
    conn: Connection,
    queue: EventQueue<Globals>,
    globals: Globals,
}

thread_local! {
    static HELPER: RefCell<Option<Helper>> = const { RefCell::new(None) };
}

/// `f` sur l'aide de cet affichage, née au premier appel (registre lu une fois).
fn with_helper<R>(display: NonNull<c_void>, f: impl FnOnce(&mut Helper) -> Option<R>) -> Option<R> {
    HELPER.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|h| h.display != display.as_ptr()) {
            // SAFETY : GPUI garde son affichage vivant tant que l'application tourne ; ce
            // `Backend` ne fait que l'emprunter (aucune fermeture à sa destruction).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let mut queue = conn.new_event_queue::<Globals>();
            conn.display().get_registry(&queue.handle(), ());
            let mut globals = Globals::default();
            queue.roundtrip(&mut globals).ok()?;
            *slot = Some(Helper {
                display: display.as_ptr(),
                conn,
                queue,
                globals,
            });
        }
        f(slot.as_mut()?)
    })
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
    scale: f64,
    frame: RectPt,
    visible: bool,
    size: (u32, u32),
}

impl WaylandSurface {
    /// `None` sans `wl_subcompositor` (aucun compositeur Wayland courant n'en manque).
    pub fn create(anchor: &WindowAnchor) -> Option<Self> {
        let parts = with_helper(anchor.display, |h| {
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
            Some(Parts {
                conn: h.conn.clone(),
                child,
                sub: Some(sub),
                viewport,
                target,
            })
        })?;
        Some(Self {
            display: anchor.display,
            parts: Some(parts),
            scale: anchor.scale,
            frame: RectPt::default(),
            visible: false,
            size: (0, 0),
        })
    }

    fn apply(&mut self) {
        let f = self.frame;
        self.size = (
            ((f.width * self.scale).round() as u32).max(1),
            ((f.height * self.scale).round() as u32).max(1),
        );
        let Some(parts) = &self.parts else { return };
        let Some(sub) = &parts.sub else { return };
        // Cachée : posée hors de la fenêtre (une sous-surface n'a pas de « masquer »). La place
        // s'applique au prochain commit de la page (GPUI en fait un à chaque image).
        let (x, y) = if self.visible {
            (f.x.round() as i32, f.y.round() as i32)
        } else {
            (-100_000, -100_000)
        };
        sub.set_position(x, y);
        let (w, h) = ((f.width.round() as i32).max(1), (f.height.round() as i32).max(1));
        match &parts.viewport {
            Some(v) => v.set_destination(w, h),
            None => parts.child.set_buffer_scale((self.scale.round() as i32).max(1)),
        }
        parts.child.commit();
        let _ = parts.conn.flush();
        // Les évènements de nos objets (entrée sur un écran, échelle préférée) : vidés, ignorés.
        let _ = with_helper(self.display, |h| h.queue.dispatch_pending(&mut h.globals).ok());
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
        vec![
            (
                "wlhostvk-surface-size".into(),
                format!("{}x{}", self.size.0.max(2), self.size.1.max(2)),
            ),
            ("gpu-context".into(), "wlhostvk".into()),
            ("wid".into(), wid.to_string()),
        ]
    }

    fn size_option(&self) -> &'static str {
        "wlhostvk-surface-size"
    }

    fn frame(&self) -> Option<RectPt> {
        (self.visible && self.parts.is_some()).then_some(self.frame)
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
