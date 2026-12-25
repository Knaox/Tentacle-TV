//! L'ÉCOUTE, plein cadre : la pochette, le titre et ses gestes ; en face, en très grand, ce qui vient — un clic y
//! saute — ou la file entière, à ranger ; au pied, la vague du titre et son transport. Aux couleurs de la
//! pochette, en sombre comme en clair : toute la page est une scène.
use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::motion::mover::mover;
use tentacle_gpui_kit::{comeback, page, t};

use super::listening_moves::Moves;
use super::listening_parts::LINE;
use crate::components::cover_turn;
use crate::components::empty;
use crate::components::scene::scene_sized;
use crate::components::sound_wave::seek_wave;
use crate::data::models::Track;
use crate::player::runtime::{self, OctavePlayer};
use crate::player::state::QueueEntry;
use crate::shell::dock::{Shown, clock, queue_button, stop_button, volume};
use crate::shell::queue_view::{Place, QueueView};
use crate::shell::transport;

/// En dessous de cette largeur de page, la pochette et la suite se serrent.
const NARROW: f32 = 940.0;

pub struct ListeningView {
    pub(super) player: Entity<OctavePlayer>,
    pub(super) queue: Entity<QueueView>,
    /// Ce qui s'y voit, et l'endroit du titre au dernier dessin.
    shown: Shown,
    at: f64,
    ticking: bool,
    pub(super) moves: Moves,
    _player: Subscription,
}

impl ListeningView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |view, player, cx| {
            view.keep_ticking(cx);
            let (now, at) = {
                let player = player.read(cx);
                (Shown::of(player), player.position_ms())
            };
            // Le moteur redit la position trois fois par seconde : ce n'est pas du neuf. Un saut, si.
            if now != view.shown || (at - view.at).abs() > 1500.0 {
                view.shown = now;
                cx.notify();
            }
        });
        let mut view = Self {
            shown: Shown::of(player.read(cx)),
            at: 0.0,
            queue: cx.new(|cx| QueueView::new(Place::Listening, cx)),
            player,
            ticking: false,
            moves: Moves::new(cx.entity_id(), cx),
            _player: watch,
        };
        view.keep_ticking(cx);
        view
    }

    /// L'heure et la vague avancent d'une seconde à la fois, tant que ça joue.
    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |view, cx| {
            loop {
                let Ok(wait) = view.read_with(cx, |view, cx| view.player.read(cx).next_second()) else {
                    break;
                };
                cx.background_executor().timer(wait).await;
                let going = view.update(cx, |view, cx| {
                    let running = view.player.read(cx).running();
                    view.ticking = running;
                    cx.notify();
                    running
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Les prochains titres, dans l'ordre où ils joueront.
    fn coming(&self, count: usize, cx: &gpui::App) -> Vec<QueueEntry> {
        self.player.read(cx).queue.coming().take(count).cloned().collect()
    }
}

impl ListeningView {
    /// La vague, les heures, le transport ; les réglages de l'écoute de part et d'autre.
    fn foot(&self, track: &Track, narrow: bool, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let player = self.player.read(cx);
        let (position, duration) = (player.position_ms(), player.duration_ms());
        let controls = transport::transport(player, true);
        let snapshot = player.snapshot.clone();
        let side = || {
            div()
                .flex()
                .flex_1()
                .flex_basis(px(0.0))
                .min_w_0()
                .items_center()
                .gap(px(6.0))
        };
        div()
            .w_full()
            .child(div().h(px(if narrow { 52.0 } else { 64.0 })).child(seek_wave(
                "octave-listening-seek",
                &track.key,
                (position, duration),
                window,
                cx,
            )))
            .child(
                div()
                    .mt(px(10.0))
                    .flex()
                    .items_center()
                    .child(
                        side()
                            .child(clock(Some(position), true))
                            .child(crate::shell::crossfade_chip::crossfade_chip(!narrow, cx))
                            .child(stop_button("octave-listening-stop")),
                    )
                    .child(controls)
                    .child(
                        side()
                            .justify_end()
                            .child(queue_button(&self.player, cx))
                            .child(volume(
                                "octave-listening-volume",
                                &snapshot,
                                Some(if narrow { 80.0 } else { 120.0 }),
                            ))
                            .child(clock(duration, false)),
                    ),
            )
    }
}

impl Render for ListeningView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = page::height(window);
        self.at = self.player.read(cx).position_ms();
        comeback::name(t!("music:shell.nowPlaying"), cx);
        let Some(track) = self.player.read(cx).snapshot.current.clone() else {
            // Rien ne joue (arrêté d'ici, ou l'app rouverte sur cette page).
            return div()
                .pt(px(160.0))
                .child(empty::empty(
                    t!("music:player.nothing"),
                    None,
                    vec![empty::EmptyAction::find_music()],
                ))
                .into_any_element();
        };
        let width = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        let narrow = width < NARROW;
        let gap = (f32::from(window.viewport_size().width) * 0.06).clamp(32.0, 96.0);
        let column = (width - gap) * if narrow { 0.42 } else { 0.41 };
        // Le pied prend ~150 points, le titre et ses gestes ~170.
        let room = f32::from(height) - f32::from(page::TOP) - 176.0;
        let side = (room - 176.0).min(440.0).min(column).max(120.0);
        let size = (f32::from(window.viewport_size().width) * 0.034).clamp(28.0, 54.0);
        let count = ((room - 40.0) / (size * LINE)).floor().clamp(1.0, 7.0) as usize;
        let coming = self.coming(count, cx);
        let whole = self.player.read(cx).queue_open;
        self.moves.follow(&track, whole, &coming, size * LINE, window, cx);
        (self.moves.cover).follow(track.artwork_url.as_deref(), px(side), false, window, cx);
        if let Some(next) = coming.first().and_then(|entry| entry.track.artwork_url.as_deref()) {
            cover_turn::warm(next, px(side), false, window, cx);
        }
        scene_sized(height, || {
            div()
                .w_full()
                .h(height - page::TOP - px(24.0))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .gap(px(gap))
                        .child(self.left(&track, side, column, window, cx).w(px(column)).flex_none())
                        .child(self.aside(whole, room, &coming, size, window, cx)),
                )
                .child(mover(self.moves.key("foot"), self.foot(&track, narrow, window, cx)))
        })
        .into_any_element()
    }
}
