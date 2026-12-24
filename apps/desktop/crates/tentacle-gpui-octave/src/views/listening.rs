//! L'ÉCOUTE, plein cadre : la pochette, le titre et ses gestes ; en face, en très grand, ce qui vient — un clic y
//! saute — ou la file entière, à ranger ; au pied, la vague du titre et son transport. Aux couleurs de la
//! pochette, en sombre comme en clair : toute la page est une scène.
use gpui::{AnyElement, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{comeback, page, t, theme};

use super::listening_parts::{credits, next_line};

use crate::components::artwork::Artwork;
use crate::components::scene::scene_sized;
use crate::components::sound_wave::seek_wave;
use crate::components::{empty, eyebrow};
use crate::data::models::Track;
use crate::player::runtime::{self, OctavePlayer};
use crate::player::state::QueueEntry;
use crate::shell::dock::{Shown, clock, queue_button, stop_button, volume};
use crate::shell::now_playing::{heart, trouble};
use crate::shell::queue_view::{Place, QueueView};
use crate::shell::{listening_chips, transport};
use crate::theme as oc;

/// En dessous de cette largeur de page, la pochette et la suite se serrent.
const NARROW: f32 = 940.0;

pub struct ListeningView {
    player: Entity<OctavePlayer>,
    queue: Entity<QueueView>,
    /// Ce qui s'y voit, et l'endroit du titre au dernier dessin.
    shown: Shown,
    at: f64,
    ticking: bool,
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
        let queue = &self.player.read(cx).queue;
        let next = queue.user_queue.iter().chain(queue.context_queue.iter());
        next.chain(queue.suggestions.iter()).take(count).cloned().collect()
    }
}

impl ListeningView {
    /// La pochette, le titre, ses noms, ses gestes.
    fn left(&self, track: &Track, side: f32, room: f32, window: &Window, cx: &mut Context<Self>) -> gpui::Div {
        let menu = SharedString::from("octave-listening-now");
        let snapshot = &self.player.read(cx).snapshot;
        let (format, from_device) = (snapshot.format.clone(), snapshot.from_device);
        let trouble = trouble(snapshot);
        let size = (f32::from(window.viewport_size().width) * 0.046).clamp(38.0, 72.0);
        let gestures = div()
            .mt(px(12.0))
            .ml(px(-10.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_y_1()
            .child(heart(track, cx).size_10())
            .children(crate::components::quick_add::quick_add(&menu, track, cx).map(|button| button.size_10()))
            .child(crate::components::track_menu::track_menu(
                &menu, track, true, 1.0, None, cx,
            ))
            .child(
                div()
                    .ml(px(10.0))
                    .child(listening_chips::chips(track, format.as_ref(), from_device)),
            );
        div()
            .min_w_0()
            .child(
                div()
                    .size(px(side))
                    .rounded(oc::RADIUS_ART_LG)
                    .shadow(oc::shadow_art_lg())
                    .child(
                        Artwork::new("octave-listening-art", track.artwork_url.as_deref(), px(side))
                            .label(track.title.clone())
                            .radius(oc::RADIUS_ART_LG)
                            .eager()
                            .render(cx),
                    ),
            )
            .child(
                div().mt(px(22.0)).child(
                    title(track.title.clone(), TitleSize::D1)
                        .points(px(size))
                        .max_width(px(room))
                        .lines(2),
                ),
            )
            .child(div().mt(px(6.0)).child(credits(track)))
            .children(trouble.map(|text| {
                div()
                    .mt(px(6.0))
                    .text_size(px(15.0))
                    .text_color(theme::palette().status_error_fg)
                    .child(text)
            }))
            .child(gestures)
    }

    /// Ce qui vient ; ou la file entière, si on l'a demandée.
    fn right(&self, height: f32, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        if self.player.read(cx).queue_open {
            return div()
                .w_full()
                .h(px(height))
                .ml(px(-16.0))
                .child(self.queue.clone())
                .into_any_element();
        }
        let size = (f32::from(window.viewport_size().width) * 0.034).clamp(28.0, 54.0);
        let count = ((height - 40.0) / (size * 1.44)).floor().clamp(1.0, 7.0) as usize;
        let coming = self.coming(count, cx);
        let p = theme::palette();
        div()
            .w_full()
            .min_w_0()
            .child(eyebrow(t!("music:queue.upNext")).pb(px(14.0)))
            .when(coming.is_empty(), |column| {
                column.child(
                    div()
                        .text_size(px(17.0))
                        .text_color(p.text_secondary)
                        .child(t!("music:queue.empty")),
                )
            })
            .children(
                coming
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| next_line(entry, index, size)),
            )
            .into_any_element()
    }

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
                    Some(Icon::MusicNotes),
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
                        .child(div().flex_1().min_w_0().child(self.right(room, window, cx))),
                )
                .child(self.foot(&track, narrow, window, cx))
        })
        .into_any_element()
    }
}
