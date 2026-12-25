use std::cell::Cell;

use gpui::{
    Context, Entity, IntoElement, Render, Styled, TestAppContext, VisualTestContext, div, point, prelude::*, px, rgb,
    size,
};

use super::*;
use crate::carry::carry;
use crate::motion::mover::mover;

const KEY: u64 = 77;
/// L'horloge est la vraie : une machine d'intégration chargée dort 40 ms là où l'essai en demande 5. La course jouée
/// jusqu'au bout laisse donc la place d'en voir plusieurs images, celle qui ne doit pas finir dure bien plus que l'essai.
const PLAYED: Duration = Duration::from_millis(1500);
const UNFINISHED: Duration = Duration::from_secs(600);

/// Une vue qui compte ses rendus, et dont le carré se fond tant que la course n'est pas finie.
struct Card {
    since: Option<Instant>,
    lasts: Duration,
    built: Rc<Cell<usize>>,
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.built.set(self.built.get() + 1);
        let lasts = self.lasts;
        if let Some(since) = self.since.filter(|since| since.elapsed() < lasts) {
            let pose: Pose = Rc::new(move |after| SceneMove {
                opacity: after.as_secs_f32() / lasts.as_secs_f32(),
                shift: point(px(0.0), px(4.0)),
                ..SceneMove::default()
            });
            play(KEY, since, lasts, vec![(KEY, pose)], window, cx);
        }
        div()
            .size_full()
            .child(mover(KEY, div().size(px(20.0)).bg(rgb(0xffffff))))
    }
}

/// GPUI redessine toujours la vue racine : la carte est portée, comme dans une page.
struct Page(Entity<Card>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(carry(self.0.clone().into(), size(px(50.0), px(50.0))))
    }
}

fn page(card: Card, cx: &mut TestAppContext) -> (Entity<Card>, &mut VisualTestContext) {
    cx.update(crate::images::install);
    let card = cx.new(|_| card);
    let shown = card.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Page(shown));
    cx.run_until_parked();
    (card, cx)
}

#[gpui::test]
fn a_course_moves_the_scene_and_wakes_its_view_once(cx: &mut TestAppContext) {
    let built = Rc::new(Cell::new(0));
    let seen = built.clone();
    let (card, cx) = page(
        Card {
            since: None,
            lasts: PLAYED,
            built: seen,
        },
        cx,
    );
    built.set(0);
    card.update(cx, |card, cx| {
        card.since = Some(Instant::now());
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(built.get(), 1, "au départ");
    let mut opacities = Vec::new();
    let begun = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let played = cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        let shown = cx.update(|window, _| window.scene_move(KEY));
        let Some(shown) = shown.filter(|_| played > 0) else {
            break;
        };
        opacities.push(shown.opacity);
        assert!(begun.elapsed() < PLAYED * 20, "la course ne finit pas");
        assert_eq!(built.get(), 1, "en route, rien ne se reconstruit");
    }
    assert!(opacities.len() > 1 && opacities.is_sorted(), "{opacities:?}");
    assert_eq!(built.get(), 2, "à l'arrivée, une fois");
    assert!(cx.update(|_, cx| cx.global::<Running>().0.is_empty()));
}

#[gpui::test]
fn asked_again_on_the_way_it_keeps_its_clock(cx: &mut TestAppContext) {
    let built = Rc::new(Cell::new(0));
    let seen = built.clone();
    let since = Instant::now();
    let (card, cx) = page(
        Card {
            since: Some(since),
            lasts: UNFINISHED,
            built: seen,
        },
        cx,
    );
    // La vue se redessine pour autre chose, plusieurs fois : une seule course, aucune image de trop.
    for _ in 0..3 {
        card.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    assert_eq!(cx.update(|_, cx| cx.global::<Running>().0.len()), 1);
    assert!(cx.update(|window, cx| window.simulate_next_frame(cx)) <= 2);
}
