//! « Reprendre » en tête de l'accueil — `home/ResumeCard.tsx` : le titre gardé par le lecteur, là où on
//! s'était arrêté. La carte n'apparaît qu'à l'ARRIVÉE (`resumeShown` : un titre gardé, en pause, dans les
//! 1,5 s qui suivent l'arrivée — `RESUME_WINDOW_MS`) puis RESTE tant qu'il y a un titre — lecture, pause :
//! elle ne surgit jamais sous les yeux. Pochette de 80, « REPRENDRE », titre, artistes, la jauge au
//! dégradé, et Lecture/Pause (48, `octave-brand-fill`). Une vue à elle : la jauge suit la lecture.

use std::time::{Duration, Instant};

use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px, relative};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, t};

use crate::components::artwork::Artwork;
use crate::components::eyebrow;
use crate::player::actions;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;

const RESUME_WINDOW: Duration = Duration::from_millis(1500);
const TICK: Duration = Duration::from_millis(250);

pub struct ResumeCard {
    player: Entity<OctavePlayer>,
    arrived: Instant,
    shown: bool,
    ticking: bool,
    _player: Subscription,
}

impl ResumeCard {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |card, _, cx| {
            card.keep_ticking(cx);
            cx.notify();
        });
        Self {
            player,
            arrived: Instant::now(),
            shown: false,
            ticking: false,
            _player: watch,
        }
    }

    /// La jauge avance au pas de la lecture, tant que la carte est là et que ça joue.
    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || !self.shown || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |card, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = card
                    .update(cx, |card, cx| {
                        cx.notify();
                        card.player.read(cx).running()
                    })
                    .unwrap_or(false);
                if !going {
                    let _ = card.update(cx, |card, _| card.ticking = false);
                    break;
                }
            }
        })
        .detach();
    }
}

impl ResumeCard {
    /// `resumeShown` : posée à l'arrivée (un titre gardé, en pause, dans la fenêtre), puis gardée tant
    /// qu'il y a un titre.
    pub fn decide(&mut self, cx: &gpui::App) -> bool {
        let snapshot = &self.player.read(cx).snapshot;
        self.shown = snapshot.current.is_some()
            && (self.shown || (!snapshot.wants_play && self.arrived.elapsed() < RESUME_WINDOW));
        self.shown
    }
}

impl Render for ResumeCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.decide(cx) {
            return div().into_any_element();
        }
        let player = self.player.read(cx);
        let Some(track) = player.snapshot.current.clone() else {
            return div().into_any_element();
        };
        let playing = player.snapshot.wants_play;
        let ratio = match player.duration_ms() {
            Some(duration) if duration > 0.0 => (player.position_ms() / duration).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        };
        let oc = oc::palette();
        let p = oc.base;
        let tip = if playing {
            t!("music:player.pause")
        } else {
            t!("music:octaveHome.resumePlay", title = track.title.clone())
        };
        let gauge = div()
            .h_1()
            .w_full()
            .overflow_hidden()
            .rounded_full()
            .bg(p.fill_soft)
            .child(
                div()
                    .h_full()
                    .w(relative(ratio))
                    .rounded_full()
                    .bg(theme::gauge_gradient()),
            );
        let button = div()
            .flex()
            .flex_none()
            .size_12()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme::cta_brand_gradient())
            .shadow(oc::shadow_play())
            .child(div().when(!playing, |glyph| glyph.ml(px(2.0))).child(icon(
                if playing { Icon::PauseFill } else { Icon::PlayFill },
                px(20.0),
                oc::night().base.cta_brand_fg,
            )));
        div()
            .px_2()
            .child(
                div()
                    .id("octave-resume")
                    .flex()
                    .w_full()
                    .max_w(px(576.0))
                    .items_center()
                    .gap_4()
                    .p_2()
                    .pr_4()
                    .rounded(oc::RADIUS_ART_LG)
                    .cursor_pointer()
                    .hover(move |style| style.bg(oc.hover))
                    .tooltip(components::tip(tip))
                    .child(
                        div().rounded(oc::RADIUS_ART).shadow(oc::shadow_art()).child(
                            Artwork::new("octave-resume-art", track.artwork_url.as_deref(), px(80.0))
                                .label(
                                    track
                                        .album
                                        .as_ref()
                                        .map_or(track.title.clone(), |album| album.title.clone()),
                                )
                                .eager()
                                .render(cx),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .gap_1()
                            .child(eyebrow(t!("music:octaveHome.resume")))
                            .child(
                                div()
                                    .truncate()
                                    .text_base()
                                    .font_weight(WEIGHT_SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(track.title.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .line_height(px(20.0))
                                    .text_color(p.text_tertiary)
                                    .child(track.artist_line()),
                            )
                            .child(gauge),
                    )
                    .child(button)
                    .on_click(|_, _, cx| actions::simple("toggle", cx)),
            )
            .into_any_element()
    }
}
