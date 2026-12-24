//! UN MORCEAU DE LISTE EN VUE À LUI, sans écrire de vue : `cell(clé, place, …, moi)` à la place de l'élément. Tant que
//! la page n'a rien de neuf à dire, il se rejoue ; et ce qui s'anime en lui (un survol) ne redessine que lui.
//!
//! ⚠️ `build` possède ce qu'il lit. Il est redemandé quand une des vues qui contiennent le morceau est réveillée
//! (`cx.notify()`), pas quand la page ne fait que défiler, ou qu'un autre morceau s'anime.
use std::rc::Rc;

use gpui::{AnyElement, App, Context, ElementId, IntoElement, Render, StyleRefinement, Window};

use super::{Carry, carry_in};

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Cell {
    build: Build,
}

/// Le morceau `key` (unique dans son parent), dans une boîte de ce style, dont la taille ne vient pas de lui.
pub fn cell(
    key: impl Into<ElementId>,
    place: StyleRefinement,
    window: &mut Window,
    cx: &mut App,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> Carry {
    let build: Build = Rc::new(build);
    let cell = window.keep_entity(key, cx, || Cell { build: build.clone() });
    if window.told_anew() {
        cell.update(cx, |cell, _| cell.build = build);
        window.redraw_view(cell.entity_id());
    }
    carry_in(cell.into(), place)
}

impl Render for Cell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.build.clone())(window, cx)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell as Count;

    use gpui::{Entity, EntityId, Styled, TestAppContext, VisualTestContext, div, prelude::*, px, rgb};

    use super::super::carry_whole;
    use super::*;

    /// Trois rangées, leur teinte dite par la page ; chacune note ses rendus et sa vue.
    struct Page {
        tint: u32,
        built: Rc<[Count<usize>; 3]>,
        views: Rc<[Count<Option<EntityId>>; 3]>,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let rows = (0..3_usize).map(|rank| {
                let (tint, built, views) = (self.tint, self.built.clone(), self.views.clone());
                let place = StyleRefinement::default().w_full().h(px(20.0)).flex_none();
                cell(rank, place, window, cx, move |window, _| {
                    built[rank].set(built[rank].get() + 1);
                    views[rank].set(Some(window.current_view()));
                    div().size_full().bg(rgb(tint + rank as u32)).into_any_element()
                })
            });
            let rows: Vec<Carry> = rows.collect();
            div().size_full().children(rows)
        }
    }

    /// Ce qui défile autour d'elle.
    struct Around {
        page: Entity<Page>,
        shift: f32,
    }

    impl Render for Around {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .pt(px(self.shift))
                .child(carry_whole(self.page.clone().into()))
        }
    }

    fn page(cx: &mut TestAppContext) -> (Entity<Page>, Entity<Around>, VisualTestContext) {
        cx.update(crate::images::install);
        let page = cx.new(|_| Page {
            tint: 0x0010_2030,
            built: Rc::default(),
            views: Rc::default(),
        });
        let window = cx.add_window(|_, _| Around {
            page: page.clone(),
            shift: 0.0,
        });
        let around = window.root(cx).expect("la page");
        let mut visual = VisualTestContext::from_window(window.into(), cx);
        visual.run_until_parked();
        // La première fois, sa hauteur était inconnue : elle se garde dès la suivante.
        page.update(&mut visual, |_, cx| cx.notify());
        visual.run_until_parked();
        page.read_with(&visual, |page, _| page.built.iter().for_each(|built| built.set(0)));
        (page, around, visual)
    }

    #[gpui::test]
    fn what_moves_in_a_cell_redraws_that_cell_only(cx: &mut TestAppContext) {
        let (page, around, mut cx) = page(cx);
        let built = |cx: &VisualTestContext| page.read_with(cx, |page, _| page.built.each_ref().map(Count::get));
        let second = page.read_with(&cx, |page, _| page.views[1].get()).expect("sa vue");
        cx.update(|_, cx| cx.notify(second));
        cx.run_until_parked();
        assert_eq!(built(&cx), [0, 1, 0], "un survol : la rangée touchée");
        for step in 1..4 {
            around.update(&mut cx, |around, cx| {
                around.shift = step as f32 * 7.0;
                cx.notify();
            });
            cx.update(|_, cx| cx.notify(second));
            cx.run_until_parked();
        }
        assert_eq!(
            built(&cx),
            [0, 4, 0],
            "la page défile en même temps : encore elle seule"
        );
        // La page a du neuf : chacune le montre dans la même image.
        page.update(&mut cx, |page, cx| {
            page.tint = 0x0040_5060;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(built(&cx), [1, 5, 1]);
        let tints = cx.update(|window, _| window.painted_quads().len());
        assert_eq!(tints, 3);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(built(&cx), [2, 6, 2], "la fenêtre refaite en entier les refait");
    }
}
