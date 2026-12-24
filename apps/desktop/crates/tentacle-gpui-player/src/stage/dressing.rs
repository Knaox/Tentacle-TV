//! L'HABILLAGE posé sur la vidéo, assemblé : les voiles, le haut (retour, titre), le pied (la barre, les
//! ronds, le temps), le panneau ouvert. Chaque forme paraît et s'efface à son rang (`chrome/presence`).

use std::time::Instant;

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::{bench, motion};

use super::PlayerStage;
use super::input::bar_fraction;
use crate::chrome::row::{row, time};
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{EDGE, HEAD_INLINE, HOVER, INLINE, RISE, ease_lift, head_top};
use crate::chrome::top::{back, heading, lead, local_mark};
use crate::chrome::track::Track;
use crate::chrome::{View, chapters, scrim};

impl PlayerStage {
    pub(super) fn chrome_layer(
        &mut self,
        view: &View,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let presence = self.chrome.presence;
        let level = |order: u32| presence.level(now, order);
        let rise = |order: u32| px(RISE * (1.0 - level(order)));
        let scrub = self.chrome.scrub.map(|(fraction, _)| fraction);
        let position = scrub.map_or(view.position, |fraction| f64::from(fraction) * view.duration);
        let chapter = self.film.chapter_at(position);
        let bar = self.bar(view, scrub, window, cx).into_any_element();
        let panels = self.panel_levels(window, cx);
        div()
            .absolute()
            .inset_0()
            .child(scrim::top(view.size.height, level(0)))
            .child(scrim::bottom(view.size.height, level(0)))
            .children(self.shelf_veil(view, &panels))
            .child(
                lead()
                    .absolute()
                    .top(head_top(window) + rise(2))
                    .left(HEAD_INLINE)
                    .right(HEAD_INLINE)
                    .opacity(level(2))
                    .child(
                        back(window, cx)
                            .occlude()
                            .on_click(cx.listener(|stage, _, _, cx| stage.leave(cx))),
                    )
                    .child(heading(&self.film.heading, window))
                    // À la suite du titre : à droite, les avatars d'un groupe la couvriraient.
                    .children(view.local.then(local_mark)),
            )
            .child(
                div()
                    .absolute()
                    .left(INLINE)
                    .right(INLINE)
                    .bottom(EDGE)
                    .child(div().relative().top(rise(1)).opacity(level(1)).child(bar))
                    .child(
                        row()
                            .child(
                                self.left_group(view, window, cx)
                                    .relative()
                                    .top(rise(0))
                                    .opacity(level(0)),
                            )
                            .child(time(position, view.duration, chapter, level(0)))
                            .child(
                                self.right_group(view, window, cx)
                                    .relative()
                                    .top(rise(1))
                                    .opacity(level(1)),
                            ),
                    ),
            )
            .children(self.panel_layers(view, panels, window, cx))
    }

    /// La barre et ses gestes : survoler vise, cliquer saute, tirer suit le doigt.
    fn bar(&self, view: &View, scrub: Option<f32>, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let aimed = self.chrome.hover.or(scrub);
        let lift = self.lift_level(aimed.is_some(), window, cx);
        let held = motion::transition("player-held", scrub.is_some(), HOVER, ease_lift(), window, cx);
        let width = view.size.width - INLINE * 2.0;
        timeline(Timeline {
            width,
            track: Track {
                progress: view.progress(scrub),
                buffered: view.buffered,
                notches: chapters::notches(&self.film.chapters, view.duration, f32::from(width)),
                lift,
                aim: aimed.or(self.chrome.last_aim),
                held,
            },
            hover: aimed.map(|fraction| self.film.peek(fraction, view.duration)),
            frame: self.chrome.trick_frame.clone().filter(|_| aimed.is_some()),
            waits: self.stall.light(std::time::Instant::now()),
        })
        .id("player-timeline")
        .occlude()
        .children(bench::probe("player.timeline"))
        .on_hover(cx.listener(|stage, hovered: &bool, _, cx| {
            if !*hovered {
                stage.chrome.hover = None;
                cx.notify();
            }
        }))
        .on_mouse_move(cx.listener(|stage, event: &MouseMoveEvent, window, cx| {
            let fraction = bar_fraction(event.position.x, window.viewport_size().width);
            stage.chrome.hover = Some(fraction);
            stage.chrome.last_aim = Some(fraction);
            stage.ask_trickplay(cx);
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|stage, event: &MouseDownEvent, window, cx| {
                let fraction = bar_fraction(event.position.x, window.viewport_size().width);
                stage.begin_scrub(fraction, cx);
                cx.stop_propagation();
            }),
        )
    }
}
