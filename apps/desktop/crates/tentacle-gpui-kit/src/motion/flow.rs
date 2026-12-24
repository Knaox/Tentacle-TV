//! LE FIL D'UNE PAGE : ses blocs, l'un sous l'autre. L'un d'eux change de hauteur (une scène s'ouvre, un tiroir se
//! ferme, une liste s'allonge) : ceux d'après GLISSENT à leur place neuve au lieu d'y sauter. La page, elle, est posée
//! tout de suite ; seul ce qu'on en voit rattrape (`mover`).
//!
//! ```ignore
//! flow: Flow::new(cx.entity_id())                          // gardé par la page
//! content().child(self.flow.head()).child(self.flow.block("bar", barre)).child(self.flow.block("grid", grille))
//! ```
//! La place d'un bloc se compte depuis la tête du fil : défiler ne le fait pas bouger. Une fenêtre qui change de
//! largeur non plus : tout s'y pose d'un coup.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, EntityId, IntoElement, Pixels, Point, SharedString, Styled, Window, canvas, div, point,
    prelude::*, px,
};

use super::mover::{self, Go, Mover, mover};
use super::spring::SLIDE;

#[derive(Default)]
struct Places {
    head: Cell<Point<Pixels>>,
    /// La place de chaque bloc depuis la tête, à sa dernière mise en place.
    blocks: RefCell<HashMap<SharedString, Bounds<Pixels>>>,
}

#[derive(Clone)]
pub struct Flow {
    salt: u64,
    places: Rc<Places>,
}

impl Flow {
    pub fn new(owner: EntityId) -> Self {
        Self {
            salt: mover::key(("flow", owner)),
            places: Rc::default(),
        }
    }

    /// La tête du fil : à poser avant ses blocs, dans la même colonne.
    pub fn head(&self) -> impl IntoElement + use<> {
        let places = self.places.clone();
        canvas(move |bounds, _, _| places.head.set(bounds.origin), |_, _, _, _| {})
            .flex_none()
            .w_full()
            .h(px(0.0))
    }

    /// Le bloc `name` : il glisse quand ce qui le précède change de hauteur.
    pub fn block(&self, name: &'static str, child: impl IntoElement) -> Mover {
        self.item(name.into(), child, |child| child.w_full())
    }

    /// Un élément d'une rangée ou d'une grille (un fauteuil) : il glisse aussi de côté quand ses voisins changent.
    pub fn seat(&self, name: impl Into<SharedString>, child: impl IntoElement) -> Mover {
        self.item(name.into(), child, |child| child.flex_none())
    }

    fn item(&self, name: SharedString, child: impl IntoElement, fits: impl FnOnce(Div) -> Div) -> Mover {
        let (key, places) = (mover::key((self.salt, &name)), self.places.clone());
        let watch = canvas(
            move |bounds, window, cx| watch(name, key, bounds, &places, window, cx),
            |_, _, _, _| {},
        );
        mover(
            key,
            fits(div().relative()).child(watch.absolute().inset_0()).child(child),
        )
    }

    /// Le prochain changement se pose sans glisser.
    pub fn forget(&self) {
        self.places.blocks.borrow_mut().clear();
    }
}

fn watch(name: SharedString, key: u64, bounds: Bounds<Pixels>, places: &Places, window: &mut Window, cx: &mut App) {
    let head = places.head.get();
    let here = Bounds::new(point(bounds.left() - head.x, bounds.top() - head.y), bounds.size);
    let Some(from) = places.blocks.borrow_mut().insert(name, here) else {
        return;
    };
    let by = (f32::from(from.left() - here.left()), f32::from(from.top() - here.top()));
    // Une autre largeur : la fenêtre, ou la colonne, a changé ; tout s'y pose d'un coup.
    if from.size.width == here.size.width && by.0.abs().max(by.1.abs()) >= 1.0 && !cx.reduce_motion() {
        mover::resettle(key, by, Go::with(SLIDE), window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, VisualTestContext, rgb};

    use super::*;

    struct Page {
        flow: Flow,
        scene: f32,
        scrolled: f32,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size(px(400.0))
                .pt(px(100.0 - self.scrolled))
                .child(self.flow.head())
                .child(div().h(px(self.scene)))
                .child(self.flow.block("grid", div().h(px(50.0)).bg(rgb(0x0000_ff00))))
        }
    }

    #[gpui::test]
    fn what_is_below_slides_but_never_for_a_scroll(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, cx| Page {
            flow: Flow::new(cx.entity_id()),
            scene: 0.0,
            scrolled: 0.0,
        });
        let page = window.root(cx).expect("la page");
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        let shown = |cx: &mut VisualTestContext| {
            cx.update(|window, _| window.painted_quads()[0].bounds.top().0 / window.scale_factor())
        };
        assert_eq!(shown(&mut cx), 100.0);
        page.update(&mut cx, |page, cx| {
            page.scrolled = 30.0;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(shown(&mut cx), 70.0, "défilée : elle suit");
        page.update(&mut cx, |page, cx| {
            page.scene = 80.0;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(shown(&mut cx), 70.0, "une scène s'ouvre : elle part d'où on la voyait");
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(4));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        assert_eq!(shown(&mut cx), 150.0);
    }
}
