//! La PLACE de la vidéo dans l'arbre de GPUI : un élément transparent dont le cadre est lu à son
//! `prepaint` (bornes en repère fenêtre, défilement compris) pour y poser la couche native, rangée
//! SOUS la vue de GPUI. La page ne peint rien à cet endroit.

use gpui::{Entity, IntoElement, Styled, canvas};

use super::player::Player;
use super::surface::{RectPt, VideoSurface};

#[derive(Default)]
pub struct SlotHandle {
    rect: Option<RectPt>,
    mounted: bool,
}

impl SlotHandle {
    /// La surface vient de naître : elle prend le cadre déjà connu, ou reste cachée.
    pub fn attach(&mut self, surface: &mut dyn VideoSurface) {
        match (self.mounted, self.rect) {
            (true, Some(rect)) => {
                surface.place(rect);
                surface.show();
            }
            _ => surface.hide(),
        }
    }

    pub fn detach(&mut self) {
        self.rect = None;
    }

    /// Nouveau cadre lu ; rend vrai s'il a changé (ou s'il revient après un démontage).
    pub fn moved(&mut self, rect: RectPt) -> bool {
        let changed = self.rect != Some(rect) || !self.mounted;
        self.rect = Some(rect);
        self.mounted = true;
        changed
    }

    pub fn unmounted(&mut self) {
        self.mounted = false;
    }
}

/// La place de la vidéo de ce lecteur : à poser là où l'image doit paraître (elle prend toute la
/// place que son parent lui donne). Sa couche suit ce cadre à chaque image dessinée.
pub fn video_slot(player: Entity<Player>) -> impl IntoElement {
    canvas(
        move |bounds, _window, cx| {
            // Hors de tout rendu d'entité (phase `prepaint`) : le lecteur peut être tenu.
            player.update(cx, |player, _| player.place(bounds.into()));
        },
        |_, _, _, _| {},
    )
    .size_full()
}
