//! L'option active RESTE À LA VUE (`scrollIntoView({ block: "nearest" })` de la palette web) : aux
//! flèches, la liste défile juste assez pour la montrer entière — rien si elle l'est déjà. Chaque socle
//! d'option relève son cadre à la peinture ; la liste porte la poignée de défilement.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{Bounds, IntoElement, Pixels, ScrollHandle, canvas, point, prelude::*, px};

#[derive(Clone)]
pub(super) struct Reveal {
    pub scroll: ScrollHandle,
    options: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
}

impl Reveal {
    pub fn new() -> Self {
        Self {
            scroll: ScrollHandle::new(),
            options: Rc::default(),
        }
    }

    /// Le relevé du cadre de l'option `index`, posé sur son socle.
    pub fn measure(&self, index: usize) -> impl IntoElement {
        let options = self.options.clone();
        canvas(
            move |bounds, _, _| {
                options.borrow_mut().insert(index, bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Fait défiler la liste jusqu'à l'option `index` (au plus près).
    pub fn reveal(&self, index: usize) {
        let Some(option) = self.options.borrow().get(&index).copied() else {
            return;
        };
        let (view, offset) = (self.scroll.bounds(), self.scroll.offset());
        let y = if option.top() < view.top() {
            offset.y + (view.top() - option.top())
        } else if option.bottom() > view.bottom() {
            offset.y - (option.bottom() - view.bottom())
        } else {
            return;
        };
        let lowest = -f32::from(self.scroll.max_offset().y);
        self.scroll
            .set_offset(point(offset.x, px(f32::from(y).clamp(lowest, 0.0))));
    }
}
