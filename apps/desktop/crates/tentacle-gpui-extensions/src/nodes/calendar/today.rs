//! AUJOURD'HUI dans un calendrier (M-15) : le jour que l'extension dit être aujourd'hui CHEZ LE CLIENT
//! (`today` du nœud, relu par elle juste après minuit) se voit d'un coup d'œil, est montré même sans sortie quand la
//! période le contient, et la page s'ouvre dessus. Aucune date n'est calculée ici : seules des chaînes
//! « AAAA-MM-JJ » se comparent.
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Context, canvas, div, prelude::*, px};

use crate::pane::Pane;

/// La marge laissée au-dessus du jour quand la page défile jusqu'à lui (la barre d'onglets du hub).
const SCROLL_MARGIN: f32 = 96.0;

impl Pane {
    /// La sonde du jour : à sa PREMIÈRE peinture pour ce jour-là, s'il est hors de vue, la page
    /// défile pour le poser en haut (avec sa marge) — une fois, jamais en reprenant la main ensuite.
    pub(super) fn today_probe(&self, today: &str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let seen: Rc<RefCell<Option<String>>> = self.ui.today_seen.clone();
        if seen.borrow().as_deref() == Some(today) {
            return div().into_any_element();
        }
        let today = today.to_owned();
        let stack = self.stack.clone();
        let handle = self.stack.upgrade().map(|stack| stack.read(cx).scroll_handle());
        canvas(
            move |bounds, window, cx| {
                let Some(handle) = handle.clone() else {
                    return;
                };
                if seen.borrow().as_deref() == Some(today.as_str()) {
                    return;
                }
                *seen.borrow_mut() = Some(today.clone());
                let mask = window.content_mask().bounds;
                let top = f32::from(bounds.origin.y - mask.origin.y);
                let visible = f32::from(mask.size.height);
                // Déjà bien en vue (dans le haut de la fenêtre) : on ne bouge rien.
                if top >= 0.0 && top + SCROLL_MARGIN.min(f32::from(bounds.size.height)) <= visible * 0.6 {
                    return;
                }
                let scrolled = -f32::from(handle.offset().y);
                let target = (scrolled + top - SCROLL_MARGIN).max(0.0);
                let stack = stack.clone();
                cx.defer(move |cx| {
                    handle.set_offset(gpui::point(px(0.0), px(-target)));
                    let _ = stack.update(cx, |_, cx| cx.notify());
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}
