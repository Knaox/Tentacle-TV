//! Ce que voit le MOTEUR de l'aperçu d'une case — les règles de la carte de bibliothèque
//! (`cards/engage.rs`, `cards/pointer.rs`) : le survol de la case OU de sa mini-carte, un pointeur
//! qui bouge au-delà du seuil, la molette, et les portes globales (`gates` : silence, défilement)
//! qui retiennent ce qui n'est pas encore ouvert. Comme sur une carte de bibliothèque (H-3), le pointeur
//! posé sur une commande du plateau ou sur les étoiles ne lance pas l'aperçu (`controls`) ; le reste
//! de la case, légende comprise, l'engage (`PosterCard.tsx` de l'extension sous CEF).
use gpui::{Context, Entity, Pixels, Point, Window};

use super::super::controls;
use super::super::drive::{Msg, PreviewDrive};
use super::super::gates::{self, PreviewGates};
use super::session::PreviewSession;
use crate::cards::shared;

/// Un cadre relevé depuis moins que ceci vaut pour l'image en cours (quelques images à 60 Hz).
const FRESH_BOUNDS: std::time::Duration = std::time::Duration::from_millis(120);
/// Le pas auquel un aperçu sollicité relit si une fenêtre couvre la page.
const COVER_CHECK: std::time::Duration = std::time::Duration::from_millis(250);

impl PreviewSession {
    /// Le pointeur entre sur la case ou sur sa mini-carte, ou en sort : la case est survolée tant
    /// qu'il est sur l'une des deux.
    pub(super) fn hover_changed(&mut self, on_mini: bool, hovered: bool, window: &Window, cx: &mut Context<Self>) {
        // Sous Wayland, un survol annoncé hors de la fenêtre n'en est pas un (`pointer.rs`).
        let hovered = hovered && crate::cards::pointer::pointer_in_window(window);
        if on_mini {
            self.mini_hover = hovered;
        } else {
            self.card_hover = hovered;
        }
        super::super::trace::line(&self.key, || {
            format!("pointeur : {} {hovered}", if on_mini { "mini-carte" } else { "case" })
        });
        let position = window.mouse_position();
        // Inconnu : tenu pour dedans (la garde d'une fermeture ne tombe qu'à une VRAIE sortie).
        self.pointer_inside = self.inside(position).unwrap_or(true);
        self.locate_control(position, cx);
        self.settle_hover(cx);
    }

    /// Le pointeur est-il dans la case (image et légende) ? `None` : on ne sait pas — le cadre n'a
    /// pas été relevé à une image RÉCENTE (une vue reprise de son cache ne rejoue pas le relevé :
    /// après un défilement, l'ancien cadre mentirait).
    fn inside(&self, position: Point<Pixels>) -> Option<bool> {
        let (bounds, at) = self.card_bounds.get()?;
        (at.elapsed() < FRESH_BOUNDS).then(|| bounds.contains(&position))
    }

    /// Le pointeur est-il sur une commande de la case (`controls`) ? Sur la mini-carte ouverte, non :
    /// elle couvre le plateau. Ne dit au moteur que ce qui change.
    pub(super) fn locate_control(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let frame = self.card_bounds.get().map(|(bounds, _)| bounds);
        let on_control = !self.mini_hover && controls::on_control(&self.controls.get(), frame, position);
        if on_control != self.on_control {
            self.on_control = on_control;
            super::super::trace::line(&self.key, || format!("sur une commande : {on_control}"));
            self.sync_engine(cx);
        }
    }

    fn settle_hover(&self, cx: &mut Context<Self>) {
        let entity = cx.entity();
        cx.defer(move |cx| {
            entity.update(cx, |session, cx| {
                session.set_hovered(session.card_hover || session.mini_hover, cx);
            });
        });
    }

    /// La page a défilé sous un pointeur immobile (GPUI ne dit « sortie » qu'à un mouvement) : la
    /// place du pointeur se relit — la case partie de sous lui n'est plus survolée (la référence,
    /// où le navigateur rejoue le survol après le défilement).
    pub(super) fn relocate(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        // Le plateau vient peut-être de paraître sous lui (ses zones sont celles de cette image).
        if self.hovered {
            self.locate_control(position, cx);
        }
        if self.card_hover && !self.mini_hover && self.inside(position) == Some(false) {
            super::super::trace::line(&self.key, || {
                format!(
                    "la case a quitté le pointeur ({position:?} hors de {:?}, image {:?})",
                    self.card_bounds.get(),
                    self.anchor.get()
                )
            });
            self.card_hover = false;
            self.pointer_inside = false;
            self.settle_hover(cx);
        }
    }

    fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered == hovered {
            return;
        }
        self.hovered = hovered;
        super::super::trace::line(&self.key, || format!("survol {hovered}"));
        if !hovered {
            self.pointer = None;
            // `gateAfterClose` : la garde ne tombe qu'à une VRAIE sortie de la case.
            if !self.pointer_inside {
                self.dismissed = false;
            }
        }
        let leaving = crate::route::current(cx).path != self.born_path;
        if hovered && !leaving && Self::enabled(cx) {
            self.ensure_drive(cx);
            // Le lecteur se préchauffe dès le survol, AVANT l'intention (D-5).
            if let Some(port) = super::super::port::port(cx) {
                port.warm(cx);
            }
        }
        self.sync_engine(cx);
    }

    /// La mini-carte n'est plus dessinée alors qu'elle tenait le survol : GPUI ne dit rien d'un
    /// élément qui n'est plus peint ; le survol revient à la case d'après la VRAIE place du pointeur.
    pub(super) fn mini_gone(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.mini_hover {
            return;
        }
        self.mini_hover = false;
        let position = window.mouse_position();
        self.card_hover = self.inside(position).unwrap_or(false);
        self.pointer_inside = self.card_hover;
        self.settle_hover(cx);
    }

    /// Le pointeur a bougé : au-delà du seuil, la machine l'apprend (il n'a pas encore choisi).
    pub(super) fn pointer_moved(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        gates::gates(cx).update(cx, |gates, cx| gates.pointer_moved(position, cx));
        self.locate_control(position, cx);
        let Some(drive) = &self.preview else {
            return;
        };
        let threshold = shared::shared(cx)
            .read(cx)
            .preview_settings()
            .map_or(6.0, |settings| settings.timing.intent_move_px as f32);
        let moved = self.pointer.is_none_or(|last| {
            let (dx, dy) = (f32::from(position.x - last.x), f32::from(position.y - last.y));
            dx.hypot(dy) > threshold
        });
        if moved {
            self.pointer = Some(position);
            drive.send(Msg::Move);
        }
    }

    /// La molette a tourné sur la case (ou sur sa mini-carte, qu'elle traverse).
    pub(super) fn wheel_turned(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        gates::gates(cx).update(cx, |gates, cx| gates.wheel(position, cx));
        if let Some(drive) = &self.preview {
            drive.send(Msg::Move);
        }
    }

    /// Les portes globales ont changé (fin du silence, fin du défilement) : la page a pu défiler
    /// sous le pointeur, sa place se relit avant de dire au moteur ce qu'il voit.
    pub(super) fn gates_changed(&mut self, gates: Entity<PreviewGates>, cx: &mut Context<Self>) {
        if !gates.read(cx).is_present() {
            self.silence(cx);
        }
        if self.hovered
            && let Some(position) = gates.read(cx).pointer()
        {
            self.relocate(position, cx);
        }
        self.sync_engine(cx);
    }

    /// Recalcule ce que voit le moteur, et ne lui dit que ce qui change.
    pub(super) fn sync_engine(&mut self, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_ref() else {
            return;
        };
        let gates = gates::gates(cx);
        let (quiet, moving, present) = {
            let gates = gates.read(cx);
            (gates.is_quiet(), gates.is_moving(), gates.is_present())
        };
        let leaving = crate::route::current(cx).path != self.born_path;
        // Une fenêtre posée sur la page (palette, feuille, menu) : la case n'est plus sous le
        // pointeur — la référence la quitte, l'aperçu s'arrête.
        let covered = crate::components::modal::is_open(cx);
        let wanted =
            present && self.hovered && Self::enabled(cx) && !leaving && !covered && !self.dismissed && !self.on_control;
        let engaged = gates::engaged(wanted, drive.visible(), self.engaged, quiet, moving);
        if engaged == self.engaged {
            return;
        }
        self.engaged = engaged;
        drive.send(Msg::Hover(engaged));
        // Rien ne dit qu'une fenêtre s'ouvre : tant que l'aperçu est sollicité, on relit.
        self.covered_watch = engaged.then(|| {
            cx.spawn(async move |session, cx| {
                loop {
                    cx.background_executor().timer(COVER_CHECK).await;
                    if session.update(cx, |session, cx| session.sync_engine(cx)).is_err() {
                        break;
                    }
                }
            })
        });
        let id = cx.entity_id();
        gates.update(cx, |gates, _| gates.set_wanting(id, engaged));
    }

    /// Au rendu : une mini-carte VUE qui s'efface sous un pointeur resté sur sa case (fin ou échec
    /// de la bande-annonce) ferme la porte globale — la voisine ne lance pas la sienne dessous.
    pub(super) fn watch_hidden(&mut self, cx: &mut Context<Self>) {
        let shown = self.preview.as_ref().is_some_and(PreviewDrive::visible);
        let hidden = self.was_shown && !shown;
        self.was_shown = shown;
        if !hidden || !self.hovered || self.dismissed || crate::components::modal::is_open(cx) {
            return;
        }
        let id = cx.entity_id();
        cx.defer(move |cx| {
            let gates = gates::gates(cx);
            if !gates.read(cx).other_wanting(id) {
                gates.update(cx, |gates, cx| gates.quiet(cx));
            }
        });
    }
}
