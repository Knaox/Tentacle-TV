//! CHACUNE SON TOUR : une ligne d'affiches approche de l'écran, dix boîtes demandent leur image. Elles redessinaient leurs
//! dix cartes dans la même image de l'écran — un trou de deux images à 240 Hz, à chaque ligne d'une grille. Encore à
//! quatre cents points de la vue, elles passent quelques-unes à la fois. Une boîte à l'écran n'attend jamais
//! (`image_box.rs`).
use std::collections::{HashMap, VecDeque};

use gpui::{App, Entity, EntityId, Global, WeakEntity, Window, WindowId};

use super::image_box::NearState;

/// Combien par image de l'écran.
const AT_ONCE: usize = 3;

type Queue = VecDeque<(WeakEntity<NearState>, EntityId)>;

/// Celles qui attendent, par fenêtre, et la vue qui les porte.
#[derive(Default)]
struct Waiting(HashMap<WindowId, Queue>);

impl Global for Waiting {}

/// À la mise en place : cette boîte approche, elle sera prévenue à son tour.
pub(super) fn wait_its_turn(state: &Entity<NearState>, window: &mut Window, cx: &mut App) {
    let queue = queue(window, cx);
    if queue.iter().any(|(known, _)| known.entity_id() == state.entity_id()) {
        return;
    }
    let idle = queue.is_empty();
    queue.push_back((state.downgrade(), window.current_view()));
    if idle {
        window.on_next_frame(admit);
    }
}

fn queue<'a>(window: &Window, cx: &'a mut App) -> &'a mut Queue {
    let id = window.window_handle().window_id();
    cx.default_global::<Waiting>().0.entry(id).or_default()
}

fn admit(window: &mut Window, cx: &mut App) {
    let mut admitted = 0;
    while admitted < AT_ONCE {
        let Some((state, view)) = queue(window, cx).pop_front() else {
            break;
        };
        // Partie avec sa carte, ou déjà servie en arrivant à l'écran : elle ne prend le tour de personne.
        let called = state.update(cx, |state, cx| {
            let waits = !std::mem::replace(&mut state.near, true);
            if waits {
                cx.notify();
            }
            waits
        });
        if matches!(called, Ok(true)) {
            cx.notify(view);
            admitted += 1;
        }
    }
    if !queue(window, cx).is_empty() {
        window.on_next_frame(admit);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, IntoElement, Render, TestAppContext, canvas, div, prelude::*};

    use super::*;

    /// Dix boîtes qui approchent dans la même image.
    struct Row(Vec<Entity<NearState>>);

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().children(self.0.iter().cloned().map(|state| {
                canvas(
                    move |_, window, cx| {
                        if !state.read(cx).near {
                            wait_its_turn(&state, window, cx);
                        }
                    },
                    |_, _, _, _| {},
                )
            }))
        }
    }

    #[gpui::test]
    fn a_row_that_comes_near_is_served_a_few_at_a_time(cx: &mut TestAppContext) {
        let boxes: Vec<_> = (0..10).map(|_| cx.new(|_| NearState::far())).collect();
        let shown = boxes.clone();
        let (_, cx) = cx.add_window_view(move |_, _| Row(shown));
        cx.run_until_parked();
        let mut served = Vec::new();
        for _ in 0..6 {
            served.push(cx.update(|_, cx| boxes.iter().filter(|state| state.read(cx).near).count()));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        assert_eq!(served, [0, 3, 6, 9, 10, 10]);
    }

    #[gpui::test]
    fn one_that_left_or_was_served_takes_nobody_s_turn(cx: &mut TestAppContext) {
        let mut boxes: Vec<_> = (0..5).map(|_| cx.new(|_| NearState::far())).collect();
        let shown = boxes.clone();
        let (row, cx) = cx.add_window_view(move |_, _| Row(shown));
        cx.run_until_parked();
        // La première arrive à l'écran avant son tour, la deuxième part avec sa carte.
        boxes[0].update(cx, |state, _| state.near = true);
        drop(boxes.remove(1));
        row.update(cx, |row, _| drop(row.0.remove(1)));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        assert!(cx.update(|_, cx| boxes.iter().all(|state| state.read(cx).near)));
    }
}
