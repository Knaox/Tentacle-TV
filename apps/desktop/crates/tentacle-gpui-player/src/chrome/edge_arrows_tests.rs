//! Les flèches de bord dans une vraie fenêtre GPUI (plateforme d'essai) : une bande de cartes, la souris qui vise la
//! flèche, qui clique, qui insiste au bout.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Point, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use tentacle_gpui_kit::rail::scroll::ScrollSide;
use tentacle_gpui_kit::wheel::HorizontalTrack;

use super::{CARDS, Click, Frame, SEASONS, continues};

const WIDE: f32 = 1000.0;
const HIGH: f32 = 180.0;
const LONG: f32 = 3000.0;

/// Ce qui s'est passé, compté.
#[derive(Clone, Default)]
struct Seen {
    steps: Rc<Cell<usize>>,
    cards: Rc<Cell<usize>>,
    /// Combien de fois la carte sous la souris a changé de survol.
    flips: Rc<Cell<usize>>,
    draws: Rc<Cell<usize>>,
}

struct Shelf {
    band: ScrollHandle,
    seen: Seen,
}

impl Render for Shelf {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let seen = self.seen.clone();
        seen.draws.set(seen.draws.get() + 1);
        let frame = Frame {
            band: self.band.clone(),
            top: 0.0,
            height: HIGH,
        };
        let hover = CARDS.hover(frame, window, cx);
        let places = (-f32::from(self.band.offset().x), LONG - WIDE);
        let go = |side: ScrollSide| -> Click {
            let (band, steps) = (self.band.clone(), seen.steps.clone());
            Box::new(move |_, window, _| {
                steps.set(steps.get() + 1);
                let by = if side == ScrollSide::Left { -400.0 } else { 400.0 };
                let at = (-f32::from(band.offset().x) + by).clamp(0.0, LONG - WIDE);
                band.set_offset(point(px(-at), px(0.0)));
                window.refresh();
            })
        };
        let sides = CARDS.draw(&hover, places, window, cx, go);
        let (cards, flips) = (seen.cards.clone(), seen.flips.clone());
        let card = div()
            .id("card")
            .flex_none()
            .w(px(LONG))
            .h_full()
            .on_hover(move |_, _, _| flips.set(flips.get() + 1))
            .on_click(move |_, _, _| cards.set(cards.get() + 1));
        let band = div()
            .id("band")
            .size_full()
            .flex()
            .horizontal_track()
            .track_scroll(&self.band)
            .child(card);
        div().size_full().child(
            div()
                .id("zone")
                .relative()
                .w(px(WIDE))
                .h(px(HIGH))
                .on_hover(hover.track)
                .child(band)
                .child(div().absolute().inset_0().children(sides)),
        )
    }
}

fn open(calm: bool, cx: &mut TestAppContext) -> (Seen, ScrollHandle, &mut VisualTestContext) {
    cx.update(|cx| cx.set_reduce_motion(calm));
    let (seen, band) = (Seen::default(), ScrollHandle::new());
    let shelf = (seen.clone(), band.clone());
    let (_, cx) = cx.add_window_view(move |_, _| Shelf {
        band: shelf.1,
        seen: shelf.0,
    });
    cx.simulate_resize(size(px(WIDE), px(600.0)));
    (seen, band, cx)
}

fn at(x: f32) -> Point<Pixels> {
    point(px(x), px(90.0))
}

/// Des images de plus, la souris arrêtée : ce que fait la scène, qui se redessine avec le film.
fn frames(count: usize, cx: &mut VisualTestContext) {
    for _ in 0..count {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn press(x: f32, cx: &mut VisualTestContext) {
    cx.simulate_mouse_down(at(x), MouseButton::Left, Modifiers::default());
    // L'appui et le relâché tombent sur deux images différentes : c'est là que le clic se perdait.
    frames(2, cx);
    cx.simulate_mouse_up(at(x), MouseButton::Left, Modifiers::default());
    frames(1, cx);
}

/// Cent clics, un aller et retour d'un bout à l'autre : chacun aboutit, la carte dessous n'en reçoit aucun.
fn a_hundred_clicks(calm: bool, cx: &mut TestAppContext) {
    let (seen, _, cx) = open(calm, cx);
    cx.simulate_mouse_move(at(500.0), None, Modifiers::default());
    frames(3, cx);
    for round in 0..20 {
        let x = if round % 2 == 0 { WIDE - 30.0 } else { 30.0 };
        cx.simulate_mouse_move(at(x), None, Modifiers::default());
        frames(2, cx);
        for _ in 0..5 {
            press(x, cx);
        }
    }
    assert_eq!((seen.steps.get(), seen.cards.get()), (100, 0));
}

#[gpui::test]
fn a_hundred_clicks_land_without_motion(cx: &mut TestAppContext) {
    // Le PC de Damien en profil économe : sans mouvement, la flèche partait à l'image même où l'on se posait dessus.
    a_hundred_clicks(true, cx);
}

#[gpui::test]
fn a_hundred_clicks_land_with_motion(cx: &mut TestAppContext) {
    a_hundred_clicks(false, cx);
}

#[gpui::test]
fn a_still_mouse_on_the_arrow_changes_nothing(cx: &mut TestAppContext) {
    let (seen, _, cx) = open(true, cx);
    cx.simulate_mouse_move(at(500.0), None, Modifiers::default());
    frames(2, cx);
    cx.simulate_mouse_move(at(WIDE - 30.0), None, Modifiers::default());
    frames(2, cx);
    let (flips, draws) = (seen.flips.get(), seen.draws.get());
    frames(60, cx);
    assert_eq!(seen.flips.get(), flips, "la carte dessous ne clignote plus");
    assert_eq!(
        seen.draws.get(),
        draws + 60,
        "aucune image de plus que celles demandées"
    );
}

#[gpui::test]
fn at_the_end_one_click_too_many_does_not_play_the_last_card(cx: &mut TestAppContext) {
    let (seen, band, cx) = open(true, cx);
    cx.simulate_mouse_move(at(WIDE - 30.0), None, Modifiers::default());
    frames(2, cx);
    band.set_offset(point(px(-(LONG - WIDE)), px(0.0)));
    frames(2, cx);
    press(WIDE - 30.0, cx);
    assert_eq!(seen.cards.get(), 0, "la zone tient sous la souris qui n'a pas bougé");
    // Partie puis revenue : plus rien ne couvre la dernière carte.
    cx.simulate_mouse_move(at(500.0), None, Modifiers::default());
    frames(2, cx);
    cx.simulate_mouse_move(at(WIDE - 30.0), None, Modifiers::default());
    frames(2, cx);
    press(WIDE - 30.0, cx);
    assert_eq!(seen.cards.get(), 1);
}

#[test]
fn an_arrow_stands_where_the_band_goes_on() {
    assert!(!continues(ScrollSide::Left, 0.0, 800.0) && continues(ScrollSide::Right, 0.0, 800.0));
    assert!(continues(ScrollSide::Left, 800.0, 800.0) && !continues(ScrollSide::Right, 798.0, 800.0));
    // Une zone couvre son rond, l'air de chaque côté compris.
    for arrows in [CARDS, SEASONS] {
        assert!(arrows.zone >= arrows.disc + 2.0 * super::ASIDE);
    }
}
