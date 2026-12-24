//! D'OÙ PART UNE FICHE : une affiche simple (hors des cartes du kit) relève la place de son image, et la dit
//! au clic (`cards::set_detail_origin`) : la fiche s'ouvre depuis elle, comme depuis une carte.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Bounds, IntoElement, Pixels, canvas, prelude::*};
use tentacle_gpui_kit::cards;

#[derive(Clone)]
pub(crate) struct Departure {
    item_id: String,
    image_url: Option<String>,
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Departure {
    pub fn new(item_id: &str, image_url: Option<String>) -> Self {
        Self {
            item_id: item_id.to_owned(),
            image_url,
            place: Rc::default(),
        }
    }

    /// À poser dans la boîte de l'image (`relative()`).
    pub fn probe(&self) -> impl IntoElement + use<> {
        let place = self.place.clone();
        canvas(move |bounds, _, _| place.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .inset_0()
            .size_full()
    }

    /// À appeler AVANT la navigation vers la fiche.
    pub fn leave(&self, cx: &mut App) {
        if let Some(bounds) = self.place.get() {
            cards::set_detail_origin(cx, self.item_id.clone(), bounds, self.image_url.clone());
        }
    }
}
