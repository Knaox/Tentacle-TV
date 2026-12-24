//! LA CARTE SE PENCHE vers le pointeur (`motion::lean`) : une affiche de grille, une vignette ; jamais celle qui s'ouvre
//! dans sa rangée, qui a déjà son mouvement.
use gpui::{AnyElement, Context, IntoElement, Pixels, Point, Window};

use super::card::TitleCard;
use crate::motion::lean;
use crate::theme;

impl TitleCard {
    /// La lumière qui suit le pointeur, sur l'image.
    pub(super) fn lit(&self) -> Option<AnyElement> {
        self.hovered
            .then(|| lean::light(&self.model.key, theme::RADIUS_LG).into_any_element())
    }

    /// Le pointeur est là, ou s'en est allé.
    pub(super) fn lean(&self, at: Option<Point<Pixels>>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.anchor.get().filter(|_| !self.opens(cx)) else {
            return;
        };
        lean::point_at(&self.model.key, frame, at, window, cx);
    }
}
