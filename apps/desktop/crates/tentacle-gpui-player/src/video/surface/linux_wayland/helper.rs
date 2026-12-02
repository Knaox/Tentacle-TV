//! L'AIDE Wayland du processus, sur la connexion de GPUI : sa propre file d'évènements et les
//! globales dont la vidéo a besoin (compositeur, sous-compositeur, `wp_viewporter`), plus la
//! présence de `zwlr_layer_shell_v1` (le PiP en superposition : KDE, wlroots — pas GNOME). Elle vit
//! tout le processus, sur le fil de l'interface : détruire une file à laquelle le registre reste
//! attaché ferait déposer ses évènements dans une file morte.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::NonNull;

use wayland_backend::client::Backend;
use wayland_client::protocol::{wl_compositor, wl_region, wl_registry, wl_subcompositor, wl_subsurface, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};

#[derive(Default)]
pub(super) struct Globals {
    pub(super) compositor: Option<wl_compositor::WlCompositor>,
    pub(super) subcompositor: Option<wl_subcompositor::WlSubcompositor>,
    pub(super) viewporter: Option<wp_viewporter::WpViewporter>,
    /// Le compositeur annonce `zwlr_layer_shell_v1` (seulement constaté : GPUI s'en sert).
    pub(super) layer_shell: bool,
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
                "zwlr_layer_shell_v1" => g.layer_shell = true,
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
pub(super) struct Helper {
    display: *mut c_void,
    pub(super) conn: Connection,
    pub(super) queue: EventQueue<Globals>,
    pub(super) globals: Globals,
}

thread_local! {
    static HELPER: RefCell<Option<Helper>> = const { RefCell::new(None) };
}

/// `f` sur l'aide de cet affichage, née au premier appel (registre lu une fois).
pub(super) fn with_helper<R>(display: NonNull<c_void>, f: impl FnOnce(&mut Helper) -> Option<R>) -> Option<R> {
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

/// Les évènements de nos objets (entrée sur un écran, échelle préférée) : vidés, ignorés.
pub(super) fn drain(display: NonNull<c_void>) {
    let _ = with_helper(display, |h| h.queue.dispatch_pending(&mut h.globals).ok());
}
