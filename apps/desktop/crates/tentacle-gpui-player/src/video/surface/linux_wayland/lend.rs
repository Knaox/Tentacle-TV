//! PiP : la vidéo PRÊTÉE à la fenêtre du PiP. La même `wl_surface` de mpv change de PARENT — une
//! sous-surface neuve sous celle de la fenêtre PiP (une surface n'a qu'un rôle à la fois :
//! l'ancienne est rendue d'abord) —, sans que mpv le sache : lecture et HDR gardés. Elle revient
//! de même sous la fenêtre principale (`reclaim`). La place de l'image dans le cadre du PiP vient
//! de son `PipHost`, que la fenêtre PiP tient à jour.
//!
//! PiP ANCRÉ : l'hôte est la fenêtre de l'application elle-même (`PipHost::above`). La vidéo ne
//! change alors PAS de parent — elle reste sa sous-surface, rangée au-dessus de la page, à la
//! place de la carte : elle suit la fenêtre d'elle-même, et rien ne clignote au passage.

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
    /// La vidéo se range AU-DESSUS de cette surface (la fenêtre de l'application : le PiP ancré,
    /// ses commandes dans un popup par-dessus) ; sinon dessous (la fenêtre PiP la recouvre).
    pub(crate) above: bool,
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
        (self.lent_frame, self.lent_sync) = (None, false);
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
        let (surface, above) = unsafe { ((*host).surface, (*host).above) };
        let id = unsafe { ObjectId::from_ptr(wl_surface::WlSurface::interface(), surface.as_ptr().cast()) }.ok()?;
        let pip = wl_surface::WlSurface::from_id(&self.parts.as_ref()?.conn, id).ok()?;
        // Déjà la sous-surface de cet hôte (la fenêtre de l'application, PiP ancré) : elle y reste.
        let stays = pip.id() == self.home.id() && !self.away;
        if !stays {
            self.reparent(&pip);
        }
        self.away = pip.id() != self.home.id();
        (self.raised, self.until_seen) = (false, false);
        (self.dest, self.held) = (None, false);
        self.lent_frame = None;
        if let Some(sub) = self.parts.as_ref().and_then(|parts| parts.sub.as_ref()) {
            restack(sub, &pip, above, &mut self.above);
        }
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

    /// La vidéo prêtée à `rect` (repère de la fenêtre hôte) : la place s'applique AVEC le dépôt
    /// suivant de cette fenêtre — sa nouvelle taille, une image de l'envol —, ni une trame avant ni
    /// une trame après. Une autre TAILLE est un état de l'enfant : la sous-surface passe
    /// SYNCHRONE (`settle_lent_now` la rend à elle-même). Un simple DÉPLACEMENT est un état du
    /// parent : il suit ce dépôt de lui-même, et mpv continue de déposer ses images librement
    /// (synchrone, une image tenue par une main immobile se figerait).
    pub(super) fn put_lent(&mut self, rect: RectPt) {
        let Some(host) = self.lent else { return };
        // SAFETY : voir `lend_to`.
        let scale = unsafe { (*host).scale.get() };
        let Some(parts) = self.parts.as_ref() else { return };
        let (w, h) = ((rect.width.round() as i32).max(1), (rect.height.round() as i32).max(1));
        let resized = self.lent_frame.replace((w, h)) != Some((w, h));
        if let Some(sub) = &parts.sub {
            if resized && !std::mem::replace(&mut self.lent_sync, true) {
                sub.set_sync();
            }
            sub.set_position(rect.x.round() as i32, rect.y.round() as i32);
        }
        if resized {
            match &parts.viewport {
                Some(v) => v.set_destination(w, h),
                None => parts.child.set_buffer_scale((scale.round() as i32).max(1)),
            }
            parts.child.commit();
        }
        let _ = parts.conn.flush();
        drain(self.display);
    }

    /// Le changement de taille est posé : la sous-surface redevient désynchronisée (mpv dépose
    /// ses images sans attendre celles de la fenêtre) ; ce qui restait en attente s'applique.
    pub(super) fn settle_lent_now(&mut self) {
        self.lent_sync = false;
        let Some(parts) = self.parts.as_ref() else { return };
        if let Some(sub) = &parts.sub {
            sub.set_desync();
        }
        let _ = parts.conn.flush();
        drain(self.display);
    }

    /// Ancrée : un dépôt À NOUS de la fenêtre de l'application (aucun tampon : sa page ne change
    /// pas) applique ce qui attend sur sa sous-surface vidéo sans attendre son image suivante.
    /// Hors d'une image de la fenêtre seulement (GPUI n'y a alors rien en attente).
    pub(super) fn commit_host_now(&mut self) {
        if self.lent.is_none() || self.away {
            return;
        }
        self.home.commit();
        if let Some(parts) = &self.parts {
            let _ = parts.conn.flush();
        }
        drain(self.display);
    }

    /// La vidéo revient sous la fenêtre principale ; sa place y est reposée par `place`.
    pub(super) fn reclaim_home(&mut self) {
        if self.lent.take().is_none() {
            return;
        }
        if std::mem::take(&mut self.away) {
            let home = self.home.clone();
            self.reparent(&home);
        } else {
            // Ancrée : elle n'avait pas quitté la fenêtre de l'application.
            self.settle_lent_now();
            (self.dest, self.held, self.lent_frame) = (None, false, None);
        }
        self.apply();
    }
}
