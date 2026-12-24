//! LA MER de l'écoute, en vue à elle SOUS la page : elle bat quinze fois par seconde au rythme du son, et seule
//! elle se redessine. En pause, elle se fige ; mouvement réduit, la même composition, fixe.
use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*};
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::theme::{Scope, ThemeMode, mode, scoped};

use super::ocean::{Ocean, sea};
use crate::components::scene::ground;
use crate::player::energy;
use crate::player::runtime::{self, OctavePlayer};

pub struct SeaView {
    player: Entity<OctavePlayer>,
    ocean: Ocean,
    ticking: bool,
    running: bool,
    _player: Subscription,
}

impl SeaView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |view, player, cx| {
            let running = player.read(cx).running();
            if running != view.running {
                view.running = running;
                cx.notify();
            }
            view.keep_ticking(cx);
        });
        cx.on_release(|view: &mut Self, cx| view.ocean.release(cx)).detach();
        let mut view = Self {
            running: player.read(cx).running(),
            player,
            ocean: Ocean::default(),
            ticking: false,
            _player: watch,
        };
        view.keep_ticking(cx);
        view
    }

    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || device::reduced_motion() || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |view, cx| {
            loop {
                cx.background_executor().timer(sea::FRAME).await;
                let going = view.update(cx, |view, cx| {
                    view.ticking = view.player.read(cx).running() && !device::reduced_motion();
                    cx.notify();
                    view.ticking
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for SeaView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let still = device::reduced_motion();
        let (rolling, playing) = {
            let player = self.player.read(cx);
            (player.running(), player.snapshot.current.is_some())
        };
        if !playing {
            return div().into_any_element();
        }
        let drive = if rolling { energy::drive(cx) } else { energy::NEUTRAL };
        // Toute la page de l'écoute est une scène, sombre en clair : son aplat est ici, sous la mer.
        scoped(Scope::Dark, || {
            div()
                .size_full()
                .relative()
                .children((mode() == ThemeMode::Light).then(ground))
                .child(self.ocean.element(rolling, still, drive, window, cx))
        })
        .into_any_element()
    }
}
