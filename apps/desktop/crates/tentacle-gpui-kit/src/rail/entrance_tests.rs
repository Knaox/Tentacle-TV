//! L'ENTRÉE d'une rangée dans une page qui défile (plateforme d'essai) : elle se joue quand on la voit, et n'y fait refaire
//! la page qu'aux seuils, jamais à chaque image.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, AppContext, Context, Entity, Render, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};

use crate::cards::CardShape;
use crate::cards::outside::OutsideTitle;
use crate::carry::carry_whole;
use crate::carry::pane::Pane;
use crate::rail::Rail;

struct Page {
    rail: Entity<Rail>,
    pane: Pane,
    built: Rc<Cell<usize>>,
}

impl Page {
    fn content(&mut self, window: &mut Window, _: &mut Context<Self>) -> AnyElement {
        self.built.set(self.built.get() + 1);
        div()
            .child(div().h(window.viewport_size().height + px(10.0)))
            .child(carry_whole(self.rail.clone().into()))
            .child(div().h(px(4000.0)))
            .into_any_element()
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.pane.element()
    }
}

/// `frames` images, la page avançant de `by` points à chacune.
fn scroll(frames: usize, by: f32, cx: &mut VisualTestContext) {
    for _ in 0..frames {
        cx.simulate_event(ScrollEvent {
            position: point(px(300.0), px(50.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-by))),
            ..ScrollEvent::default()
        });
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[gpui::test]
fn a_row_at_the_edge_does_not_rebuild_its_page_at_every_frame(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (built, handle) = (Rc::new(Cell::new(0)), ScrollHandle::new());
    let (counted, moved) = (built.clone(), handle.clone());
    let (page, cx) = cx.add_window_view(move |_, cx| Page {
        rail: cx.new(|cx| Rail::new("essai", "Une rangée", CardShape::Poster, cx)),
        pane: Pane::vertical("page", &moved, Page::content, cx),
        built: counted,
    });
    page.update(cx, |page, cx| {
        let titles = (0..6).map(|rank| {
            OutsideTitle {
                key: format!("movie:{rank}"),
                name: "Un film".into(),
                ..OutsideTitle::default()
            }
            .model()
        });
        let titles = titles.collect();
        page.rail.update(cx, |rail, cx| rail.set_cards(titles, cx));
    });
    scroll(6, 0.0, cx);
    let entrance = |cx: &mut VisualTestContext| page.read_with(cx, |page, cx| page.rail.read(cx).entrance);
    assert!(entrance(cx).held(), "sous l'écran, elle attend");
    built.set(0);
    // Son titre, puis le haut de sa piste passent le bord : on n'en voit pas encore assez.
    scroll(70, 1.0, cx);
    assert_eq!(handle.offset().y, px(-70.0));
    assert!(entrance(cx).held(), "trop peu visible");
    assert!(built.get() <= 6, "{} constructions en 70 images", built.get());
    // On la voit : elle se joue, puis se pose.
    scroll(12, 30.0, cx);
    assert!(!entrance(cx).held(), "elle entre");
}
