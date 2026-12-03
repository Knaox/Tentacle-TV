//! La PLACE de la sous-surface dans la fenêtre de l'application : son cadre (position, taille
//! montrée par `wp_viewport`), cachée ou non, dessous ou tenue par-dessus la page (`Hold`).
//!
//! Fenêtre REDIMENSIONNÉE pendant une lecture : la position suit d'elle-même le dépôt de la
//! fenêtre (c'est un état du parent), la taille non — déposée au `prepaint` de la page, elle
//! devançait l'image de la fenêtre de ~1 ms (mesuré) : à 240 Hz, une image du compositeur sur cinq
//! tombait entre les deux et montrait la vidéo à une autre taille que sa fenêtre (la déposer
//! APRÈS l'image ne fait que changer le signe : ~1 ms de retard, mesuré aussi). Le temps de ce
//! changement la sous-surface est donc SYNCHRONE : son nouveau cadre s'applique AVEC le dépôt de
//! la fenêtre, ni avant ni après ; la place de la vidéo la rend libre au tour suivant, l'image de
//! la fenêtre partie (`video/slot.rs`, `release_frame`) — synchrone, elle n'afficherait plus les
//! images de mpv qu'au rythme de la page.

use super::helper::drain;
use super::{WaylandSurface, lend};

impl WaylandSurface {
    pub(super) fn apply(&mut self) {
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
        let shown = self.visible || self.raised;
        let (x, y) = if shown {
            (f.x.round() as i32, f.y.round() as i32)
        } else {
            (-100_000, -100_000)
        };
        let (w, h) = ((f.width.round() as i32).max(1), (f.height.round() as i32).max(1));
        // Déjà montrée à une autre taille, à sa place ordinaire : la fenêtre est redimensionnée —
        // synchrone jusqu'à `release_frame` (et encore si la place est reposée d'ici là).
        let before = std::mem::replace(&mut self.dest, shown.then_some((w, h)));
        let resized = before.is_some_and(|dest| dest != (w, h));
        let held = self.visible && !self.raised && (self.held || resized);
        if held != self.held {
            self.held = held;
            match held {
                true => sub.set_sync(),
                false => sub.set_desync(),
            }
        }
        sub.set_position(x, y);
        lend::restack(sub, &self.home, self.raised, &mut self.above);
        match &parts.viewport {
            Some(v) => v.set_destination(w, h),
            None => parts.child.set_buffer_scale((self.scale.round() as i32).max(1)),
        }
        parts.child.commit();
        let _ = parts.conn.flush();
        drain(self.display);
    }

    /// L'image de la fenêtre est partie avec le nouveau cadre : la sous-surface redevient libre
    /// (mpv dépose ses images sans attendre celles de la page).
    pub(super) fn release_frame_now(&mut self) {
        if !std::mem::take(&mut self.held) {
            return;
        }
        if let Some(parts) = &self.parts {
            if let Some(sub) = &parts.sub {
                sub.set_desync();
            }
            let _ = parts.conn.flush();
        }
        drain(self.display);
    }
}
