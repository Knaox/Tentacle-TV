//! La FILE D'ATTENTE en vue à elle : la barre de lecture bat à côté sans qu'elle se redessine. Posée à droite
//! de la page (`Place::Side`, une plaque du verre des panneaux), ou dans l'écran de l'écoute (`Place::Listening`).
use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;

use super::queue_panel::queue_panel;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Side,
    Listening,
}

pub struct QueueView {
    player: Entity<OctavePlayer>,
    place: Place,
    epoch: u64,
    _watching: Vec<Subscription>,
}

impl QueueView {
    pub fn new(place: Place, cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watching = vec![
            cx.observe(&player, |view, player, cx| {
                let epoch = player.read(cx).queue_epoch;
                if view.epoch != epoch {
                    view.epoch = epoch;
                    cx.notify();
                }
            }),
            crate::data::art::observe(cx),
            crate::data::likes::observe(cx),
            crate::components::track_menu::observe(cx),
            crate::components::fade::observe(cx),
        ];
        Self {
            epoch: player.read(cx).queue_epoch,
            player,
            place,
            _watching: watching,
        }
    }
}

impl Render for QueueView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let queue = self.player.read(cx).queue.clone();
        let player = self.player.clone();
        let close = move |cx: &mut gpui::App| {
            player.update(cx, |player, cx| {
                player.queue_open = false;
                cx.notify();
            });
        };
        let content = queue_panel(&queue, close, window, cx);
        match self.place {
            Place::Listening => div().size_full().child(content).into_any_element(),
            Place::Side => glass::surface("octave.queue", GlassSpec::surface().radius(22.0))
                .occlude()
                .size_full()
                .overflow_hidden()
                .plate(oc::RADIUS_PANEL, Grade::Deep)
                .shadow(oc::shadow_float())
                .child(content)
                .into_any_element(),
        }
    }
}
