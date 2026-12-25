use std::cell::Cell;

use gpui::{Context, IntoElement, Render, Styled, TestAppContext, div, point, prelude::*, px, rgb};

use super::*;
use crate::motion::mover::mover;

const KEY: u64 = 77;
const LASTS: Duration = Duration::from_millis(60);

/// Une vue qui compte ses rendus, et dont le carré se fond tant que la course n'est pas finie.
struct Card {
    since: Option<Instant>,
    built: Rc<Cell<usize>>,
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.built.set(self.built.get() + 1);
        if let Some(since) = self.since.filter(|since| since.elapsed() < LASTS) {
            let pose: Pose = Rc::new(|after| SceneMove {
                opacity: after.as_secs_f32() / LASTS.as_secs_f32(),
                shift: point(px(0.0), px(4.0)),
                ..SceneMove::default()
            });
            play(KEY, since, LASTS, vec![(KEY, pose)], window, cx);
        }
        div()
            .size_full()
            .child(mover(KEY, div().size(px(20.0)).bg(rgb(0xffffff))))
    }
}

#[gpui::test]
fn asked_again_on_the_way_it_keeps_its_clock(cx: &mut TestAppContext) {
    let built = Rc::new(Cell::new(0));
    let seen = built.clone();
    let since = Instant::now();
    let (card, cx) = cx.add_window_view(move |_, _| Card {
        since: Some(since),
        built: seen,
    });
    // La vue se redessine pour autre chose, plusieurs fois : une seule course, aucune image de trop.
    for _ in 0..3 {
        card.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    assert_eq!(cx.update(|_, cx| cx.global::<Running>().0.len()), 1);
    assert!(cx.update(|window, cx| window.simulate_next_frame(cx)) <= 2);
}
