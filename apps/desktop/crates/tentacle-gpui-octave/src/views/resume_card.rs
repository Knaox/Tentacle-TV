//! LE HÉROS de l'accueil : le titre en cours, ou celui qu'on avait laissé — sa pochette en grand, son nom, sa
//! vague, « Reprendre ». Un clic ailleurs que sur le bouton ouvre l'écoute.
//!
//! Une vue à elle, qui ne se redessine que si un bâtonnet de la vague s'allume (toutes les deux ou trois
//! secondes) : la barre de lecture dit déjà l'heure, seconde par seconde.
use std::time::Duration;

use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bench, route, t, theme};

use crate::components::artwork::Artwork;
use crate::components::scene::content_width;
use crate::components::sound_wave::{lit, wave};
use crate::paths;
use crate::player::actions;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;

const TICK: Duration = Duration::from_secs(1);

pub struct ResumeCard {
    player: Entity<OctavePlayer>,
    ticking: bool,
    /// La largeur de la vague au dernier rendu, et ce qui s'y voyait : bâtonnets allumés, titre, joue-t-il.
    width: f32,
    shown: (usize, Option<String>, bool),
    _player: Subscription,
}

impl ResumeCard {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |card, _, cx| {
            card.keep_ticking(cx);
            card.settle(cx);
        });
        let mut card = Self {
            player,
            ticking: false,
            width: 0.0,
            shown: (0, None, false),
            _player: watch,
        };
        card.keep_ticking(cx);
        card
    }

    fn now(&self, cx: &gpui::App) -> (usize, Option<String>, bool) {
        let player = self.player.read(cx);
        let key = player.snapshot.current.as_ref().map(|track| track.key.clone());
        (lit(self.width, false, ratio(player)), key, player.snapshot.wants_play)
    }

    fn settle(&mut self, cx: &mut Context<Self>) {
        let now = self.now(cx);
        if now != self.shown {
            self.shown = now;
            cx.notify();
        }
    }

    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |card, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = card.update(cx, |card, cx| {
                    card.settle(cx);
                    card.ticking = card.player.read(cx).running();
                    card.ticking
                });
                if !going.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }
}

fn ratio(player: &OctavePlayer) -> f32 {
    match player.duration_ms() {
        Some(duration) if duration > 0.0 => (player.position_ms() / duration).clamp(0.0, 1.0) as f32,
        _ => 0.0,
    }
}

impl Render for ResumeCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let player = self.player.read(cx);
        let Some(track) = player.snapshot.current.clone() else {
            return div().into_any_element();
        };
        let playing = player.snapshot.wants_play;
        let (part, position) = (ratio(player), player.position_ms());
        let whole = f32::from(window.viewport_size().width);
        let side = px((whole * 0.28).clamp(180.0, 330.0));
        let gap = px(36.0);
        let room = px(content_width(window, cx)) - side - gap;
        self.width = f32::from(room);
        self.shown = self.now(cx);
        let p = theme::palette();
        let mut credit = track.artist_line();
        if let Some(album) = track.album.as_ref().filter(|album| album.title != track.title) {
            credit.push_str(", ");
            credit.push_str(&album.title);
        }
        let line = if playing {
            t!("mueOctave:listening")
        } else {
            t!(
                "mueOctave:resumeAt",
                time = crate::shell::duration_label(Some(position))
            )
        };
        let button = Button::new(
            "octave-resume-play",
            if playing {
                t!("music:player.pause")
            } else {
                t!("common:resume")
            },
        )
        .variant(ButtonVariant::Play)
        .size(ButtonSize::Large)
        .icon(if playing { Icon::PauseFill } else { Icon::PlayFill })
        .on_click(|_, _, cx| {
            cx.stop_propagation();
            actions::simple("toggle", cx);
        });
        div()
            .id("octave-resume")
            .children(bench::probe("octave-resume"))
            .mt(px(34.0))
            .flex()
            .items_end()
            .gap(gap)
            .cursor_pointer()
            .on_click(|_, _, cx| route::navigate(paths::LISTENING, cx))
            .child(
                div()
                    .flex_none()
                    .size(side)
                    .rounded(oc::RADIUS_ART_LG)
                    .shadow(oc::shadow_art_lg())
                    .child(
                        Artwork::new("octave-resume-art", track.artwork_url.as_deref(), side)
                            .label(track.title.clone())
                            .radius(oc::RADIUS_ART_LG)
                            .eager()
                            .render(cx),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pb(px(6.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .line_height(px(22.0))
                            .font_weight(theme::WEIGHT_650)
                            .text_color(p.accent)
                            .child(line),
                    )
                    .child(
                        div().mt(px(6.0)).child(
                            title(track.title.clone(), TitleSize::D0)
                                .points(px((whole * 0.09).clamp(56.0, 150.0)))
                                .max_width(room)
                                .lines(2),
                        ),
                    )
                    .child(div().mt(px(18.0)).h(px(40.0)).child(wave(&track.key, part)))
                    .child(
                        div()
                            .mt(px(20.0))
                            .flex()
                            .items_center()
                            .gap(px(14.0))
                            .child(button)
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(15.0))
                                    .text_color(p.text_secondary)
                                    .child(credit),
                            ),
                    ),
            )
            .into_any_element()
    }
}
