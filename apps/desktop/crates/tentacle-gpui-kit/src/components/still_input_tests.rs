use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, Render, ScrollDelta, ScrollEvent, ScrollHandle, Styled, TestAppContext, VisualTestContext, div, point,
    prelude::*, px, size,
};

use super::*;
use crate::carry::pane::Pane;

/// Une page qui défile, un champ en son milieu ; elle compte ses constructions.
struct Page {
    field: Entity<InputState>,
    pane: Pane,
    built: Rc<Cell<usize>>,
}

impl Page {
    fn content(&mut self, _: &mut Window, _: &mut Context<Self>) -> AnyElement {
        self.built.set(self.built.get() + 1);
        div()
            .child(div().h(px(100.0)))
            .child(div().w(px(200.0)).child(still_input(&self.field)))
            .child(div().h(px(4000.0)))
            .into_any_element()
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.pane.element()
    }
}

#[gpui::test]
fn a_field_that_scrolls_does_not_rebuild_its_page(cx: &mut TestAppContext) {
    cx.update(gpui_base::init);
    cx.update(crate::images::install);
    let (built, scroll) = (Rc::new(Cell::new(0)), ScrollHandle::new());
    let (counted, moved) = (built.clone(), scroll.clone());
    let (page, cx) = cx.add_window_view(move |window, cx| Page {
        field: cx.new(|cx| InputState::new(window, cx)),
        pane: Pane::new("page", &moved, Page::content, cx),
        built: counted,
    });
    let settle = |cx: &mut VisualTestContext| cx.run_until_parked();
    settle(cx);
    // Elle vient de se refaire à une autre place : c'est là que la boucle commençait.
    scroll.set_offset(point(px(0.0), px(-20.0)));
    page.update(cx, |_, cx| cx.notify());
    settle(cx);
    built.set(0);
    for _ in 0..20 {
        cx.simulate_event(ScrollEvent {
            position: point(px(50.0), px(50.0)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(-1.0))),
            ..ScrollEvent::default()
        });
        settle(cx);
    }
    assert_eq!(scroll.offset().y, px(-40.0));
    assert!(built.get() <= 2, "{} constructions en vingt images", built.get());
}

#[test]
fn a_field_in_use_or_resized_still_speaks() {
    let (small, large) = (size(px(100.0), px(20.0)), size(px(200.0), px(20.0)));
    assert!(only_moved(Some(small), small, false));
    assert!(!only_moved(None, small, false), "la première fois");
    assert!(!only_moved(Some(small), large, false));
    assert!(
        !only_moved(Some(small), small, true),
        "il a la main : son curseur, ses fenêtres le suivent"
    );
}
