//! La surface où mpv dessine, sa place dans la fenêtre et sa mise à l'échelle : ce qui survit au cœur.

use wayland_client::Connection;
use wayland_client::protocol::{wl_subsurface, wl_surface};
use wayland_protocols::wp::viewporter::client::wp_viewport;

use super::WlhostTarget;

/// Ce qui doit survivre au contexte Vulkan de mpv : la `wl_surface` où il dessine.
pub(super) struct Parts {
    pub(super) conn: Connection,
    pub(super) child: wl_surface::WlSurface,
    pub(super) sub: Option<wl_subsurface::WlSubsurface>,
    pub(super) viewport: Option<wp_viewport::WpViewport>,
    /// Lue par mpv à la naissance de sa sortie (`--wid`).
    pub(super) target: Box<WlhostTarget>,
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
