use std::cell::Cell;
use std::rc::Rc;

use gpui::{Context, Entity, Modifiers, Render, Styled, TestAppContext, VisualTestContext, div, prelude::*, px, rgb};

use super::*;
use crate::carry::carry;
use crate::motion::spring::{TOUCH, VOYAGE};

/// Une affiche qui compte ses dessins et ses clics, dans une page qui compte les siens.
struct Poster {
    built: Rc<Cell<usize>>,
    clicked: Rc<Cell<usize>>,
}

impl Render for Poster {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.built.set(self.built.get() + 1);
        let clicked = self.clicked.clone();
        div()
            .id("poster")
            .size(px(50.0))
            .bg(rgb(0x00ff_0000))
            .on_click(move |_, _, _| clicked.set(clicked.get() + 1))
    }
}

struct Page {
    poster: Entity<Poster>,
    built: Rc<Cell<usize>>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.built.set(self.built.get() + 1);
        let poster = carry(self.poster.clone().into(), gpui::size(px(50.0), px(50.0)));
        div()
            .size(px(300.0))
            .pl(px(100.0))
            .pt(px(100.0))
            .child(mover(KEY, poster))
    }
}

struct Root(Entity<Page>);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .overflow_hidden()
            .child(carry(self.0.clone().into(), gpui::size(px(300.0), px(300.0))))
    }
}

const KEY: u64 = 7;

struct Seen {
    page: Rc<Cell<usize>>,
    poster: Rc<Cell<usize>>,
    clicked: Rc<Cell<usize>>,
}

fn open(cx: &mut TestAppContext) -> (Seen, VisualTestContext) {
    cx.update(crate::images::install);
    let seen = Seen {
        page: Rc::default(),
        poster: Rc::default(),
        clicked: Rc::default(),
    };
    let (page, built, clicked) = (seen.page.clone(), seen.poster.clone(), seen.clicked.clone());
    let window = cx.add_window(|_, cx| {
        let poster = cx.new(|_| Poster { built, clicked });
        Root(cx.new(|_| Page { poster, built: page }))
    });
    let visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    (seen, visual)
}

/// Où se voit l'affiche, en points : sa gauche, sa largeur, son opacité.
fn shown(cx: &mut VisualTestContext) -> Option<(f32, f32, f32)> {
    cx.update(|window, _| {
        let k = window.scale_factor();
        let quads = window.painted_quads();
        let quad = quads.first()?;
        let solid = quad.background.as_solid()?;
        Some((quad.bounds.left().0 / k, quad.bounds.size.width.0 / k, solid.a))
    })
}

/// Une image de l'écran, 16 ms plus tard.
fn frame(cx: &mut VisualTestContext) {
    std::thread::sleep(std::time::Duration::from_millis(4));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

#[gpui::test]
fn it_flies_home_and_nothing_is_rebuilt(cx: &mut TestAppContext) {
    let (seen, mut cx) = open(cx);
    assert_eq!(shown(&mut cx), Some((100.0, 50.0, 1.0)));
    let before = (seen.page.get(), seen.poster.get());
    let from = Pose {
        x: 80.0,
        opacity: 0.5,
        ..Pose::REST
    };
    cx.update(|window, cx| leave_from(KEY, from, Go::with(VOYAGE), window, cx));
    cx.run_until_parked();
    assert_eq!(
        shown(&mut cx),
        Some((180.0, 50.0, 0.5)),
        "la première image le montre d'où il part"
    );
    let mut last = 180.0;
    for _ in 0..6 {
        frame(&mut cx);
        let at = shown(&mut cx).expect("visible").0;
        assert!(at < last, "{at} < {last}");
        last = at;
    }
    let built = || (seen.page.get(), seen.poster.get());
    assert_eq!(built(), before, "ni la page ni l'affiche ne se sont redessinées");
    // Cliquable à sa place d'arrivée pendant qu'il vole (l'appui, lui, l'éclaire : elle se redessine).
    cx.simulate_click(point_at(110.0), Modifiers::default());
    assert_eq!(seen.clicked.get(), 1);
    frame(&mut cx);
    let before = built();
    for _ in 0..400 {
        frame(&mut cx);
    }
    assert_eq!(shown(&mut cx), Some((100.0, 50.0, 1.0)));
    assert_eq!(built(), before);
    let idle = cx.update(|window, cx| {
        (
            window.scene_move(KEY),
            window.simulate_next_frame(cx),
            moves(KEY, window, cx),
        )
    });
    assert_eq!(idle, (None, 0, false), "au repos, plus rien ne tourne");
}

fn point_at(x: f32) -> gpui::Point<gpui::Pixels> {
    gpui::point(px(x), px(110.0))
}

#[gpui::test]
fn turned_around_it_leaves_from_where_the_eye_sees_it(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx);
    cx.update(|window, cx| leave_from(KEY, Pose::at(80.0, 0.0), Go::with(VOYAGE), window, cx));
    (0..4).for_each(|_| frame(&mut cx));
    let seen = shown(&mut cx).expect("visible").0;
    // Sa place recule de 30 : il est toujours là où on le voyait, 30 plus loin de chez lui.
    cx.update(|window, cx| resettle(KEY, (30.0, 0.0), Go::with(VOYAGE), window, cx));
    cx.run_until_parked();
    let now = shown(&mut cx).expect("visible").0;
    assert!((now - seen - 30.0).abs() < 1.0, "{seen} puis {now}");
}

#[gpui::test]
fn it_stays_where_it_is_sent(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx);
    let grown = Pose {
        scale: 1.2,
        ..Pose::REST
    };
    cx.update(|window, cx| go(KEY, grown, Go::with(TOUCH), window, cx));
    (0..400).for_each(|_| frame(&mut cx));
    let (left, width, _) = shown(&mut cx).expect("visible");
    assert!(
        (left - 95.0).abs() < 0.6 && (width - 60.0).abs() < 1.1,
        "{left} {width}"
    );
    assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
}

#[gpui::test]
fn with_reduced_motion_it_only_fades(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.update(|window, cx| resettle(KEY, (90.0, 40.0), Go::with(VOYAGE), window, cx));
    cx.run_until_parked();
    (0..3).for_each(|_| frame(&mut cx));
    let (left, width, opacity) = shown(&mut cx).expect("visible");
    assert_eq!((left, width), (100.0, 50.0));
    assert!(opacity > 0.0 && opacity < 1.0, "{opacity}");
}
