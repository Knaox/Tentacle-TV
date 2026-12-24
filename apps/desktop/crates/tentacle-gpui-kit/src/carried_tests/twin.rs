//! Les deux pages jumelles des essais : trente rangées de douze cartes, portées ou ordinaires.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, AppContext, Context, Entity, IntoElement, Modifiers, Pixels, Render, ScrollHandle,
    StyleRefinement, Styled, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, rgb,
};

use crate::wheel::HorizontalTrack;

pub(super) const CARD: (f32, f32) = (90.0, 60.0);

/// Une carte : un fond, une ombre, un coin qui dépasse, et ce qu'elle a compté.
pub(super) struct Card {
    pub(super) tint: u32,
    pub(super) renders: Rc<Cell<usize>>,
    pub(super) clicks: Rc<Cell<usize>>,
    /// Une image qui se chargerait après tant de points de défilement.
    pub(super) room: Option<f32>,
}

impl Render for Card {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders.set(self.renders.get() + 1);
        let (clicks, room) = (self.clicks.clone(), self.room);
        let bounded = gpui::canvas(
            move |_, window, _| {
                if let Some(room) = room {
                    window.limit_carry(px(-1e6)..px(1e6), px(-room)..px(room));
                }
            },
            |_, _, _, _| {},
        );
        div()
            .id("card")
            .size_full()
            .bg(rgb(self.tint))
            .hover(|style| style.bg(rgb(0x00ff_ffff)))
            .shadow_md()
            .child(bounded.absolute().size_0())
            .child(
                div()
                    .size(px(20.0))
                    .overflow_hidden()
                    .child(div().ml(px(10.0)).size(px(30.0)).bg(rgb(self.tint / 2))),
            )
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
    }
}

/// Une rangée de cartes, qui défile de côté sous sa découpe.
pub(super) struct Row {
    pub(super) cards: Vec<Entity<Card>>,
    pub(super) track: ScrollHandle,
    pub(super) carried: bool,
}

pub(super) fn placed(view: AnyView, carried: bool, (width, height): (Pixels, Pixels)) -> AnyElement {
    if carried {
        let style = StyleRefinement::default().w(width).h(height).flex_none();
        return view.carried(style).into_any_element();
    }
    div().w(width).h(height).flex_none().child(view).into_any_element()
}

impl Render for Row {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let size = (px(CARD.0), px(CARD.1));
        let cards = self.cards.iter();
        div().size_full().pt(px(10.0)).child(
            div()
                .id("track")
                .flex()
                .gap(px(7.0))
                .horizontal_track()
                .track_scroll(&self.track)
                .children(cards.map(|card| placed(card.clone().into(), self.carried, size))),
        )
    }
}

pub(super) struct Page {
    pub(super) rows: Vec<Entity<Row>>,
    pub(super) scroll: ScrollHandle,
    pub(super) carried: bool,
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let size = (window.viewport_size().width, px(80.0));
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(
                self.rows
                    .iter()
                    .map(|row| placed(row.clone().into(), self.carried, size)),
            )
    }
}

pub(super) struct Twin {
    pub(super) page: Entity<Page>,
    pub(super) renders: Rc<Cell<usize>>,
    pub(super) clicks: Rc<Cell<usize>>,
}

pub(super) fn twin(carried: bool, room: Option<f32>, cx: &mut TestAppContext) -> (Twin, VisualTestContext) {
    let (renders, clicks) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (counted, clicked) = (renders.clone(), clicks.clone());
    let window = cx.add_window(move |_, cx| {
        let row = |rank: u32, cx: &mut Context<Page>| {
            let cards = (0..12).map(|index| {
                cx.new(|_| Card {
                    tint: 0x0010_2030 + rank * 0x1000 + index * 0x0b,
                    renders: counted.clone(),
                    clicks: clicked.clone(),
                    room,
                })
            });
            let cards = cards.collect();
            cx.new(|_| Row {
                cards,
                track: ScrollHandle::new(),
                carried,
            })
        };
        Page {
            rows: (0..30).map(|rank| row(rank, cx)).collect(),
            scroll: ScrollHandle::new(),
            carried,
        }
    });
    let page = window.root(cx).expect("la page");
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    // D'office en (0, 0), il éclairerait la carte du coin.
    visual.simulate_mouse_move(point(px(-90.0), px(-90.0)), None, Modifiers::default());
    visual.run_until_parked();
    renders.set(0);
    (Twin { page, renders, clicks }, visual)
}

/// Ce qui se voit, dans l'ordre : chaque rectangle rogné, sa couleur.
pub(super) fn seen(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|window, _| {
        let quads = window.painted_quads();
        let shown = quads.iter().map(|quad| {
            let at = quad.bounds.intersect(&quad.content_mask.bounds);
            format!("{at:?} {:?}", quad.background)
        });
        let mut shown: Vec<String> = shown.collect();
        // Deux rectangles qui ne se touchent pas n'ont pas d'ordre entre eux.
        shown.sort();
        shown
    })
}
