//! LA DÉCISION d'une visite : la place est tenue, puis c'est le logo ou le nom, et l'on n'y revient pas.
use std::time::{Duration, Instant};

use gpui::{Context, Subscription, Task};

use super::store::{self, Status};

/// Ce qu'on attend un logo, à compter du premier rendu de son titre.
const PATIENCE: Duration = Duration::from_millis(300);

/// Ce qui a été décidé pour cette visite.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Choice {
    Waiting,
    /// Le logo ; et quand il est venu après la page.
    Logo(Option<Instant>),
    Written,
}

pub(super) struct Visit {
    choice: Choice,
    /// Le premier rendu de son titre.
    since: Option<Instant>,
    _store: Subscription,
    _patience: Option<Task<()>>,
}

impl Visit {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let store = store::shared(cx);
        Self {
            choice: Choice::Waiting,
            since: None,
            _store: cx.observe(&store, |visit, _, cx| {
                if visit.choice != Choice::Written {
                    cx.notify();
                }
            }),
            _patience: None,
        }
    }

    /// Décide avec ce qu'on sait à cette image.
    pub(super) fn decide(&mut self, status: &Status, cx: &mut Context<Self>) -> Choice {
        if self.choice != Choice::Waiting {
            return self.choice;
        }
        let late = self
            .since
            .is_some_and(|since| since.elapsed() > Duration::from_millis(20));
        match status {
            Status::Ready(_) => self.choice = Choice::Logo(late.then(Instant::now)),
            Status::Nothing => self.choice = Choice::Written,
            Status::Coming => {
                let since = *self.since.get_or_insert_with(Instant::now);
                if since.elapsed() >= PATIENCE {
                    self.choice = Choice::Written;
                } else if self._patience.is_none() {
                    self._patience = Some(cx.spawn(async move |visit, cx| {
                        cx.background_executor().timer(PATIENCE).await;
                        let _ = visit.update(cx, |_, cx| cx.notify());
                    }));
                }
            }
        }
        self.choice
    }
}

#[cfg(test)]
mod tests {
    use super::super::store::Logo;
    use super::*;

    fn visit(cx: &mut gpui::TestAppContext) -> gpui::Entity<Visit> {
        use gpui::AppContext;
        cx.update(|cx| cx.new(Visit::new))
    }

    #[gpui::test]
    fn the_place_is_held_a_moment_and_a_missing_logo_is_written(cx: &mut gpui::TestAppContext) {
        let waiting = visit(cx);
        cx.update(|cx| {
            waiting.update(cx, |visit, cx| {
                assert!(visit.decide(&Status::Coming, cx) == Choice::Waiting && visit.since.is_some());
                assert!(visit.decide(&Status::Nothing, cx) == Choice::Written);
            });
        });
    }

    #[gpui::test]
    fn a_written_title_stays_written_until_the_next_visit(cx: &mut gpui::TestAppContext) {
        let late = visit(cx);
        cx.update(|cx| {
            late.update(cx, |visit, cx| {
                visit.since = Instant::now().checked_sub(PATIENCE);
                assert!(visit.decide(&Status::Coming, cx) == Choice::Written);
                // Le logo arrive enfin : trop tard, personne ne voit le titre se changer.
                let image = crate::images::render_image_from_bgra(1, 1, vec![255; 4]).expect("un pixel");
                let logo = Logo {
                    image,
                    shape: super::super::place::Shape {
                        width: 3.0,
                        height: 1.0,
                        density: 0.5,
                    },
                    pixels: (3.0, 1.0),
                    reach: 0.0,
                };
                assert!(visit.decide(&Status::Ready(logo), cx) == Choice::Written);
            });
        });
    }
}
