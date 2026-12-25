//! Ce que voit le MOTEUR de l'aperçu d'une carte — `engineHovered`, `engineEngaged`,
//! `pointerSpot` et `quietAfterHide` de la référence. Le survol de la carte n'y suffit pas :
//! l'aperçu ne part que sur l'IMAGE (ni sur le plateau ou les étoiles, ni sur la légende), jamais
//! sur une carte refusée (Échap, clic ailleurs) ni pendant la sortie de la page, et les portes
//! globales (`preview::gates` : silence, défilement) retiennent ce qui n'est pas encore ouvert.
use gpui::{Bounds, Context, Pixels, Point};

use super::card::TitleCard;
use super::preview::controls;
use super::preview::drive::{Msg, PreviewDrive};
use super::preview::gates;

/// Le pas auquel un aperçu sollicité relit si une fenêtre couvre la page.
const COVER_CHECK: std::time::Duration = std::time::Duration::from_millis(250);

impl TitleCard {
    /// Où est le pointeur dans la carte (`pointerSpot`) : sur la mini-carte ouverte, c'est l'image ;
    /// sur une commande ou dans sa zone (plateau, étoiles), une commande ; hors du cadre de
    /// l'image (la légende), dehors.
    pub(super) fn locate_pointer(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let (on_control, off_image) = if self.mini_hover {
            (false, false)
        } else {
            let inside = self.anchor.get().is_some_and(|frame| frame.contains(&position));
            let mut zones: [Option<Bounds<Pixels>>; 2] = self.controls.get();
            // Les étoiles, effacées par la bande-annonce, ne sont plus un bouton.
            if self.playing(cx) > 0.5 {
                zones[controls::STARS] = None;
            }
            let control = inside && controls::on_control(&zones, None, position);
            (control, !inside)
        };
        if (on_control, off_image) != (self.on_control, self.off_image) {
            self.on_control = on_control;
            self.off_image = off_image;
            self.sync_engine(cx);
        }
    }

    /// Au rendu d'une carte survolée : la place du pointeur relue (la page a pu défiler sous lui,
    /// le plateau vient peut-être de paraître sous lui — ses zones sont celles de l'image d'avant).
    pub(super) fn relocate_pointer(&mut self, window: &gpui::Window, cx: &mut Context<Self>) {
        if !self.hovered {
            return;
        }
        let position = window.mouse_position();
        let entity = cx.entity();
        cx.defer(move |cx| entity.update(cx, |card, cx| card.locate_pointer(position, cx)));
    }

    /// Les portes globales ont changé (fin du silence, fin du défilement) : la page a pu défiler
    /// sous le pointeur, sa place se relit avant de dire au moteur ce qu'il voit.
    pub(super) fn gates_changed(&mut self, gates: gpui::Entity<gates::PreviewGates>, cx: &mut Context<Self>) {
        // Tentacle n'est plus devant : le son et l'image s'arrêtent maintenant, sans attendre la machine.
        if !gates.read(cx).is_present() {
            self.silence(cx);
        }
        // La page défile : le menu du clic droit se referme (la carte s'en va).
        if self.context_menu_open() && gates.read(cx).is_scrolling() {
            self.close_context_menu(cx);
        }
        if self.hovered
            && let Some(position) = gates.read(cx).pointer()
        {
            self.locate_pointer(position, cx);
        }
        if gates.read(cx).is_scrolling() {
            self.calm_down(cx);
        }
        self.sync_engine(cx);
    }

    /// Recalcule ce que voit le moteur, et ne lui dit que ce qui change.
    pub(super) fn sync_engine(&mut self, cx: &mut Context<Self>) {
        self.sync_open(cx);
        let Some(drive) = self.preview.as_ref() else {
            return;
        };
        let gates = gates::gates(cx);
        let (quiet, moving, present) = {
            let gates = gates.read(cx);
            let moving = gates.is_moving() || !gates.hand_moved();
            (gates.is_quiet(), moving, gates.is_present())
        };
        let leaving = crate::route::current(cx).path != self.born_path;
        // En économie d'énergie (M-8), aucun aperçu ne se lance au survol : un cœur de mpv de plus.
        let enabled = !crate::device::power_saving()
            && self
                .shared
                .read(cx)
                .preview_settings()
                .is_none_or(|settings| settings.enabled);
        // Une fenêtre posée sur la page (palette, feuille, menu) : la carte n'est plus sous le
        // pointeur — la référence la quitte (Chromium rejoue le survol), l'aperçu s'arrête.
        let covered = crate::components::modal::is_open(cx);
        // Une carte tranquille ne lance rien d'elle-même ; demandée, elle joue quels que soient les réglages du survol.
        let allowed = self.asked || (enabled && !self.still());
        let wanted = present && self.hovered && allowed && !leaving && !covered && !self.dismissed;
        // Un bouton, les étoiles, la légende, le menu : rien ne COMMENCE sous eux ; une bande-annonce qui joue y
        // continue, on vient justement cliquer. Seule la sortie de la carte l'arrête.
        let elsewhere = self.on_control || self.off_image || self.context_menu_open();
        let open = drive.visible() || self.asked;
        let engaged = gates::engaged(wanted, open, self.engaged, quiet, moving || elsewhere);
        if engaged == self.engaged {
            return;
        }
        self.engaged = engaged;
        drive.send(Msg::Hover(engaged));
        // Rien ne dit qu'une fenêtre s'ouvre : tant que l'aperçu est sollicité, on relit (rien au repos).
        self.covered_watch = engaged.then(|| {
            cx.spawn(async move |card, cx| {
                loop {
                    cx.background_executor().timer(COVER_CHECK).await;
                    if card.update(cx, |card, cx| card.sync_engine(cx)).is_err() {
                        break;
                    }
                }
            })
        });
        let card = cx.entity_id();
        gates.update(cx, |gates, _| gates.set_wanting(card, engaged));
    }

    /// Au rendu : une mini-carte VUE qui s'efface sous un pointeur resté sur sa carte (fin ou échec
    /// de la bande-annonce) ferme la porte globale — la voisine qu'elle recouvrait ne lance pas la
    /// sienne sous un pointeur immobile. Pas quand une autre prend la place, ni quand le survol a
    /// pris fin, ni après une fermeture qui l'a déjà fait (`dismissed`).
    pub(super) fn watch_hidden(&mut self, cx: &mut Context<Self>) {
        let shown = self.preview.as_deref().is_some_and(PreviewDrive::visible);
        let hidden = self.was_shown && !shown;
        self.was_shown = shown;
        // Une page couverte par une fenêtre a QUITTÉ la carte (référence) : pas de silence pour autant.
        if !hidden || !self.hovered || self.dismissed || crate::components::modal::is_open(cx) {
            return;
        }
        let card = cx.entity_id();
        cx.defer(move |cx| {
            let gates = gates::gates(cx);
            if !gates.read(cx).other_wanting(card) {
                gates.update(cx, |gates, cx| gates.quiet(cx));
            }
        });
    }
}
