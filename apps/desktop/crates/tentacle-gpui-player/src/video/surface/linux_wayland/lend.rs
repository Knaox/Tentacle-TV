//! PiP : la vidéo PRÊTÉE à la fenêtre du PiP. La même `wl_surface` de mpv change de PARENT — une
//! sous-surface neuve sous celle de la fenêtre PiP (une surface n'a qu'un rôle à la fois :
//! l'ancienne est rendue d'abord) —, sans que mpv le sache : lecture et HDR gardés. Elle revient
//! de même sous la fenêtre principale (`reclaim`). La place de l'image dans le cadre du PiP vient
//! de son `PipHost`, que la fenêtre PiP tient à jour.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::NonNull;

use wayland_backend::client::ObjectId;
use wayland_client::Proxy;
use wayland_client::protocol::{wl_subsurface, wl_surface};

use super::WaylandSurface;
use super::helper::{drain, with_helper};
use crate::video::surface::{Hold, RectPt};

/// La fenêtre qui reçoit la vidéo prêtée : sa `wl_surface`, son échelle, et la place de l'image
/// en elle (le cadre l'entoure), en points. Tenue par la fenêtre PiP, vivante tant que la vidéo
/// lui est prêtée.
pub struct PipHost {
    pub(crate) surface: NonNull<c_void>,
    /// L'échelle de son écran : une fenêtre naît à 1, le compositeur dit la sienne juste après.
    pub(crate) scale: Cell<f64>,
    pub(crate) picture: Cell<RectPt>,
}

/// Range la sous-surface AU-DESSUS de la page (`raised` : elle change de fenêtre) ou dessous ;
/// `above` retient ce qui est demandé. Appliqué au dépôt suivant de la fenêtre.
pub(super) fn restack(sub: &wl_subsurface::WlSubsurface, home: &wl_surface::WlSurface, raised: bool, above: &mut bool) {
    if std::mem::replace(above, raised) != raised {
        match raised {
            true => sub.place_above(home),
            false => sub.place_below(home),
        }
    }
}

impl WaylandSurface {
    /// Une sous-surface neuve sous `parent` ; l'ancienne est rendue d'abord.
    pub(super) fn reparent(&mut self, parent: &wl_surface::WlSurface) {
        let display = self.display;
        let Some(parts) = self.parts.as_mut() else { return };
        let sub = with_helper(display, |h| {
            let subcompositor = h.globals.subcompositor.clone()?;
            if let Some(old) = parts.sub.take() {
                old.destroy();
            }
            let sub = subcompositor.get_subsurface(&parts.child, parent, &h.queue.handle(), ());
            sub.set_desync();
            sub.place_below(parent);
            Some(sub)
        });
        parts.sub = sub;
        (self.raised, self.until_seen, self.above) = (false, false, false);
        (self.dest, self.held) = (None, false);
    }

    /// Tient la vidéo par-dessus la page, ou la rend à sa place dessous (`Hold`).
    pub(super) fn hold_now(&mut self, hold: Hold) {
        let raised = match hold {
            Hold::Leaving | Hold::Returning => true,
            Hold::Seen if !self.until_seen => return,
            Hold::Seen | Hold::Release => false,
        };
        if raised || self.raised {
            (self.raised, self.until_seen) = (raised, hold == Hold::Returning);
            self.apply();
        }
    }

    /// La vidéo passe sous la fenêtre de `host` (un `PipHost`), à la place de l'image ; rend la
    /// nouvelle taille en pixels.
    pub(super) fn lend_to(&mut self, host: *const c_void) -> Option<(u32, u32)> {
        let host = host.cast::<PipHost>();
        if host.is_null() {
            return None;
        }
        // SAFETY : la fenêtre PiP garde son `PipHost` vivant tant que la vidéo lui est prêtée ;
        // sa `wl_surface` est celle de sa fenêtre GPUI, vivante d'ici à sa fermeture.
        let surface = unsafe { (*host).surface };
        let id = unsafe { ObjectId::from_ptr(wl_surface::WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
        let pip = wl_surface::WlSurface::from_id(&self.parts.as_ref()?.conn, id).ok()?;
        self.reparent(&pip);
        self.lent = Some(host);
        self.fit_lent_now()
    }

    /// La vidéo prêtée suit la place de l'image dans le PiP (redimensionné, rouvert ailleurs) ;
    /// rend la taille en pixels que mpv doit rendre.
    pub(super) fn fit_lent_now(&mut self) -> Option<(u32, u32)> {
        let host = self.lent?;
        // SAFETY : voir `lend_to`.
        let (picture, scale) = unsafe { ((*host).picture.get(), (*host).scale.get()) };
        self.put_lent(picture);
        self.size = (
            ((picture.width * scale).round() as u32).max(1),
            ((picture.height * scale).round() as u32).max(1),
        );
        Some(self.size)
    }

    /// La vidéo prêtée à `rect` (repère de la fenêtre PiP), SYNCHRONE : la place s'applique AVEC
    /// le dépôt suivant de la fenêtre PiP — sa nouvelle taille, ou une image de l'envol —, ni une
    /// trame avant ni une trame après. `settle_lent_now` la rend à elle-même.
    pub(super) fn put_lent(&mut self, rect: RectPt) {
        let Some(host) = self.lent else { return };
        // SAFETY : voir `lend_to`.
        let scale = unsafe { (*host).scale.get() };
        let Some(parts) = self.parts.as_ref() else { return };
        if let Some(sub) = &parts.sub {
            sub.set_sync();
            sub.set_position(rect.x.round() as i32, rect.y.round() as i32);
        }
        let (w, h) = ((rect.width.round() as i32).max(1), (rect.height.round() as i32).max(1));
        match &parts.viewport {
            Some(v) => v.set_destination(w, h),
            None => parts.child.set_buffer_scale((scale.round() as i32).max(1)),
        }
        parts.child.commit();
        let _ = parts.conn.flush();
        drain(self.display);
    }

    /// Le changement de taille est posé : la sous-surface redevient désynchronisée (mpv dépose
    /// ses images sans attendre celles de la fenêtre) ; ce qui restait en attente s'applique.
    pub(super) fn settle_lent_now(&mut self) {
        let Some(parts) = self.parts.as_ref() else { return };
        if let Some(sub) = &parts.sub {
            sub.set_desync();
        }
        let _ = parts.conn.flush();
        drain(self.display);
    }

    /// La vidéo revient sous la fenêtre principale ; sa place y est reposée par `place`.
    pub(super) fn reclaim_home(&mut self) {
        if self.lent.take().is_none() {
            return;
        }
        let home = self.home.clone();
        self.reparent(&home);
        self.apply();
    }
}
