//! LE CADRE D'UNE PAGE QUI DÉFILE, son contenu porté d'un bloc. Une page se redessinait en entier à chaque cran : le
//! défilement réveille la vue où il est écrit, et c'était la sienne. Ici il vit dans une vue à part ; le contenu ne se
//! reconstruit que quand la page change.
//!
//! ```ignore
//! // Au constructeur, une fois :          pane: Pane::new("stats-page", &scroll, Self::content, cx)
//! // Au rendu, pour toute la page :       self.pane.element()
//! fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement
//! ```
//! ⚠️ Le contenu ne lit pas le défilement : il ne se redessine plus avec lui. Ce qui en dépend (une liste fenêtrée)
//! borne sa course par `Window::limit_carry`.
use gpui::{
    AnyElement, AnyView, App, Context, Entity, ScrollHandle, SharedString, Subscription, WeakEntity, Window, div,
    prelude::*,
};

use super::carry_whole;

pub type Draw<P> = fn(&mut P, &mut Window, &mut Context<P>) -> AnyElement;

pub struct Pane {
    frame: AnyView,
}

struct Frame {
    id: SharedString,
    /// Un geste de côté (une rangée qu'on fait défiler) ne fait pas défiler la page.
    vertical: bool,
    scroll: ScrollHandle,
    content: AnyView,
}

struct Content<P: 'static> {
    page: WeakEntity<P>,
    draw: Draw<P>,
    /// Elle remplit sa boîte (un rail, un panneau) ; sinon, sa hauteur est celle de son contenu.
    fills: bool,
    _page: Subscription,
}

/// Un morceau d'une vue `P`, en vue à lui : il ne se reconstruit que quand `P` change, pas quand une de ses voisines
/// s'anime (le décor d'une scène sous ses mots). À poser par `carry` ou `carry_whole`.
pub fn part<P: 'static>(page: &Entity<P>, draw: Draw<P>, cx: &mut App) -> AnyView {
    content(page, false, draw, cx)
}

/// Comme `part`, pour un morceau qui remplit la boîte où `carry_in` le pose (un rail, un panneau).
pub fn filling_part<P: 'static>(page: &Entity<P>, draw: Draw<P>, cx: &mut App) -> AnyView {
    content(page, true, draw, cx)
}

fn content<P: 'static>(page: &Entity<P>, fills: bool, draw: Draw<P>, cx: &mut App) -> AnyView {
    let part = cx.new(|cx| Content {
        page: page.downgrade(),
        draw,
        fills,
        _page: cx.observe(page, |_, _, cx| cx.notify()),
    });
    part.into()
}

impl Pane {
    pub fn new<P: 'static>(
        id: impl Into<SharedString>,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        Self::framed(id.into(), false, scroll, draw, cx)
    }

    /// Une page qui porte des rangées : un geste de côté est à elles.
    pub fn vertical<P: 'static>(
        id: impl Into<SharedString>,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        Self::framed(id.into(), true, scroll, draw, cx)
    }

    fn framed<P: 'static>(
        id: SharedString,
        vertical: bool,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        let content = part(&cx.entity(), draw, cx);
        let frame = cx.new(|_| Frame {
            id,
            vertical,
            scroll: scroll.clone(),
            content,
        });
        Self { frame: frame.into() }
    }

    /// Le cadre, à la taille de son parent.
    pub fn element(&self) -> AnyElement {
        self.frame.clone().into_any_element()
    }
}

impl Render for Frame {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .size_full()
            .overflow_y_scroll()
            .when(self.vertical, |frame| frame.restrict_scroll_to_axis())
            .track_scroll(&self.scroll)
            .children(crate::bench::probe(self.id.clone()))
            .child(carry_whole(self.content.clone()))
    }
}

impl<P: 'static> Render for Content<P> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draw = self.draw;
        let content = self.page.update(cx, |page, cx| draw(page, window, cx));
        div()
            .w_full()
            .when(self.fills, |part| part.h_full())
            .children(content.ok())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{Entity, TestAppContext, VisualTestContext, point, px, rgb, size};

    use super::*;

    /// Des blocs l'un sous l'autre, chacun à une part de la largeur : portés d'un bloc, ou écrits dans la page.
    struct Blocks {
        heights: Vec<f32>,
        scroll: ScrollHandle,
        pane: Option<Pane>,
        renders: Rc<Cell<usize>>,
    }

    impl Blocks {
        fn content(&mut self, _: &mut Window, _: &mut Context<Self>) -> AnyElement {
            self.renders.set(self.renders.get() + 1);
            let blocks = self.heights.iter().enumerate().map(|(rank, height)| {
                let tint = 0x0010_2030 + rank as u32 * 0x0b0b;
                div()
                    .h(px(*height))
                    .mt(px(9.0))
                    .bg(rgb(tint))
                    .child(div().w_1_2().h(px(12.0)).bg(rgb(tint / 3)))
            });
            div().pt(px(30.0)).children(blocks).into_any_element()
        }
    }

    impl Render for Blocks {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if let Some(pane) = &self.pane {
                return pane.element();
            }
            div()
                .id("plain")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll.clone())
                .child(self.content(window, cx))
                .into_any_element()
        }
    }

    fn page(carried: bool, cx: &mut TestAppContext) -> (Entity<Blocks>, VisualTestContext) {
        let window = cx.add_window(move |_, cx| {
            let scroll = ScrollHandle::new();
            let pane = carried.then(|| Pane::new("blocks", &scroll, Blocks::content, cx));
            Blocks {
                heights: (0..24).map(|rank| 40.0 + rank as f32 * 7.0).collect(),
                scroll,
                pane,
                renders: Rc::default(),
            }
        });
        let page = window.root(cx).expect("la page");
        let visual = VisualTestContext::from_window(window.into(), cx);
        visual.run_until_parked();
        (page, visual)
    }

    fn seen(cx: &mut VisualTestContext) -> Vec<String> {
        cx.update(|window, _| {
            let quads = window.painted_quads();
            let shown = quads.iter().map(|quad| {
                let at = quad.bounds.intersect(&quad.content_mask.bounds);
                format!("{at:?} {:?}", quad.background)
            });
            shown.collect()
        })
    }

    #[gpui::test]
    fn a_page_carried_whole_shows_what_the_page_would(cx: &mut TestAppContext) {
        cx.update(crate::images::install);
        let (plain, mut on_plain) = page(false, cx);
        let (carried, mut on_carried) = page(true, cx);
        // Le défilement réveille la vue où il est écrit ; ici, à la main.
        let scroll = |page: &Entity<Blocks>, to: f32, cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                page.read(cx).scroll.set_offset(point(px(0.0), px(-to)));
                match &page.read(cx).pane {
                    Some(pane) => cx.notify(pane.frame.entity_id()),
                    None => window.refresh(),
                }
            });
            cx.run_until_parked();
        };
        for to in [0.0, 45.0, 300.0, 1200.5, 90.0] {
            scroll(&plain, to, &mut on_plain);
            scroll(&carried, to, &mut on_carried);
            assert_eq!(seen(&mut on_plain), seen(&mut on_carried), "défilée de {to}");
        }
        let built = carried.read_with(&on_carried, |page, _| page.renders.get());
        assert!(built <= 2, "le défilement ne la reconstruit pas ({built})");

        // Un bloc grandit : sa hauteur suit dans la même image, et la course de la page avec elle.
        for (page, cx) in [(&plain, &mut on_plain), (&carried, &mut on_carried)] {
            page.update(cx, |page, cx| {
                page.heights[1] = 400.0;
                page.heights.push(500.0);
                cx.notify();
            });
            cx.run_until_parked();
        }
        assert_eq!(seen(&mut on_plain), seen(&mut on_carried), "un bloc a grandi");
        let course =
            |page: &Entity<Blocks>, cx: &VisualTestContext| page.read_with(cx, |page, _| page.scroll.max_offset().y);
        assert_eq!(course(&plain, &on_plain), course(&carried, &on_carried));

        // La fenêtre se resserre.
        for cx in [&mut on_plain, &mut on_carried] {
            cx.simulate_resize(size(px(700.0), px(420.0)));
            cx.run_until_parked();
        }
        assert_eq!(seen(&mut on_plain), seen(&mut on_carried), "la fenêtre a changé");
    }

    /// Une rangée et ses marges, au-dessus d'un bloc.
    struct Margined;

    impl Render for Margined {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().mt(px(11.0)).mb(px(24.0)).h(px(50.0)).bg(rgb(0x0012_3456))
        }
    }

    struct Above {
        row: Entity<Margined>,
        carried: bool,
    }

    impl Render for Above {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = self.row.clone();
            let row = match self.carried {
                true => carry_whole(row.into()).into_any_element(),
                false => row.into_any_element(),
            };
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(row)
                .child(div().h(px(20.0)).bg(rgb(0x0065_4321)))
        }
    }

    #[gpui::test]
    fn a_view_carried_whole_keeps_its_margins(cx: &mut TestAppContext) {
        cx.update(crate::images::install);
        let shown = [false, true].map(|carried| {
            let row = cx.new(|_| Margined);
            let window = cx.add_window(|_, _| Above {
                row: row.clone(),
                carried,
            });
            let mut visual = VisualTestContext::from_window(window.into(), cx);
            // Trois images : la première, celle qui la mesure, celle qui la rejoue.
            let images = [false, true, false].map(|again| {
                if again {
                    row.update(&mut visual, |_, cx| cx.notify());
                }
                visual.update(|window, _| window.refresh());
                visual.run_until_parked();
                seen(&mut visual)
            });
            images
        });
        assert_eq!(shown[0], shown[1]);
    }
}
