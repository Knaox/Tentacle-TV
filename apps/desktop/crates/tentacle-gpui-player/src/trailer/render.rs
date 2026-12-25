//! L'ARBRE du lecteur de bande-annonce, calqué sur celui du lecteur (`stage/render.rs`) : la place de la vidéo,
//! la surface cliquable, l'attente, puis l'habillage. La barre est la même, sans chapitre ni vignette.

use std::time::Instant;

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Pixels, Render, Size, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::theme::hex;
use tentacle_gpui_kit::{bench, motion};

use super::controls::Controls;
use super::stage::{Shown, TrailerStage};
use crate::chrome::flash::{FLASH, SKIP_BADGE, playback_badge, skip_badge};
use crate::chrome::peek::Peek;
use crate::chrome::row::{row, time};
use crate::chrome::scrim;
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{EDGE, HEAD_INLINE, HOVER, INLINE, LIFT, RISE, ease_lift, head_top};
use crate::chrome::top::{Heading, back, heading, lead};
use crate::chrome::track::Track;
use crate::stage::input::bar_fraction;
use crate::stage::lights;
use crate::video::video_slot;

/// Le noir sous la vidéo tant qu'elle n'a pas d'image (jamais l'image d'avant, jamais la page).
const STAGE_INK: u32 = 0x000000;

impl TrailerStage {
    fn heading(&self) -> Heading {
        Heading {
            title: self.heading_title().into(),
            ..Heading::default()
        }
    }

    /// Le haut : le rond de sortie, l'en-tête, les pastilles — posés d'emblée pendant l'attente et
    /// sur l'écran « indisponible » (une sortie toujours visible), au rythme des commandes sinon.
    fn top(&self, level: f32, shift: Pixels, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        lead()
            .absolute()
            .top(head_top(window) + shift)
            .left(HEAD_INLINE)
            .right(HEAD_INLINE)
            .opacity(level)
            .child(
                back(window, cx)
                    .occlude()
                    .children(bench::probe("trailer.close"))
                    .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
            )
            .child(heading(&self.heading(), window))
            .child(div().flex_1())
            .child(self.top_chips(cx).occlude())
    }

    /// L'habillage d'une vidéo qui joue.
    fn chrome_layer(
        &self,
        area: Size<Pixels>,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = self.player.read(cx).state();
        let duration = state.duration_seconds.unwrap_or(0.0);
        let position = state.position_seconds.unwrap_or(0.0);
        let buffered = state
            .buffered
            .iter()
            .find(|range| range.start <= position && position <= range.end)
            .map_or(0.0, |range| {
                if duration > 0.0 {
                    (range.end / duration) as f32
                } else {
                    0.0
                }
            });
        let view = Controls {
            paused: state.paused,
            volume: state.volume,
            muted: state.muted,
            fullscreen: window.is_fullscreen(),
        };
        let presence = self.chrome.presence;
        let level = |order: u32| presence.level(now, order);
        let rise = |order: u32| px(RISE * (1.0 - level(order)));
        let scrub = self.chrome.scrub.map(|(fraction, _)| fraction);
        let lifted = self.chrome.hover.is_some() || scrub.is_some();
        let lift = motion::transition("trailer-lift", lifted, LIFT, ease_lift(), window, cx);
        let held = motion::transition("trailer-held", scrub.is_some(), HOVER, ease_lift(), window, cx);
        let hover = self.chrome.hover.or(scrub);
        let progress = match scrub {
            Some(fraction) => fraction.clamp(0.0, 1.0),
            None if duration > 0.0 => (position / duration).clamp(0.0, 1.0) as f32,
            None => 0.0,
        };
        let bar = timeline(Timeline {
            width: area.width - INLINE * 2.0,
            track: Track {
                progress,
                buffered,
                lift,
                aim: hover.or(self.chrome.last_aim),
                held,
                ..Track::default()
            },
            hover: hover.map(|fraction| Peek {
                fraction,
                seconds: f64::from(fraction) * duration,
                chapter: None,
            }),
            waits: self.stall.light(now),
            ..Timeline::default()
        })
        .id("trailer-timeline")
        .occlude()
        .children(bench::probe("trailer.timeline"))
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if !*hovered {
                this.chrome.hover = None;
                cx.notify();
            }
        }))
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
            let fraction = bar_fraction(event.position.x, window.viewport_size().width);
            this.chrome.hover = Some(fraction);
            this.chrome.last_aim = Some(fraction);
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                this.begin_scrub(bar_fraction(event.position.x, window.viewport_size().width), cx);
                cx.stop_propagation();
            }),
        );
        let shown_position = scrub.map_or(position, |fraction| f64::from(fraction) * duration);
        div()
            .absolute()
            .inset_0()
            .child(scrim::top(area.height, level(0)))
            .child(scrim::bottom(area.height, level(0)))
            .child(self.top(level(2), rise(2), window, cx))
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
                            .child(time(shown_position, duration, None, level(0)))
                            .child(
                                self.right_group(view, window, cx)
                                    .relative()
                                    .top(rise(1))
                                    .opacity(level(1)),
                            ),
                    ),
            )
            .into_any_element()
    }

    /// Les témoins du lecteur : lecture / pause et son au centre, la pilule de saut.
    fn witness_layers(
        &mut self,
        started: bool,
        now: Instant,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let mut layers = Vec::new();
        let buffering = self.player.read(cx).state().buffering;
        if self.stall.step(started && buffering, now) {
            window.request_animation_frame();
        }
        if let Some((kind, born)) = self.chrome.flash {
            let age = now.saturating_duration_since(born);
            if age < FLASH && started {
                layers.push(playback_badge(kind, age.as_secs_f32() / FLASH.as_secs_f32()).into_any_element());
                window.request_animation_frame();
            } else {
                self.chrome.flash = None;
            }
        }
        if let Some((delta, at)) = self.chrome.skip {
            let age = now.saturating_duration_since(at);
            if age < SKIP_BADGE {
                let opacity = (age.as_secs_f32() / 0.12).min(1.0);
                layers.push(skip_badge(delta, opacity).into_any_element());
                window.request_animation_frame();
            } else {
                self.chrome.skip = None;
            }
        }
        layers
    }
}

impl Render for TrailerStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let area = window.viewport_size();
        let started = self.player.read(cx).state().started;
        let playing = self.shown == Shown::Playing;
        if !self.chrome.presence.settled(now) {
            window.request_animation_frame();
        }
        // Le clavier revient à la scène à sa première image et quand une fenêtre modale qui la
        // couvrait se ferme (elle rend le focus à la page d'AVANT, ou à la coquille) — jamais
        // pendant qu'une modale est là, jamais à chaque image. Une modale de la page d'où l'on
        // vient (la feuille d'une extension) est suspendue sous la scène : elle ne couvre rien.
        let covered = tentacle_gpui_kit::components::modal::covers(cx);
        let uncovered = std::mem::replace(&mut self.covered, covered) && !covered;
        if !covered && (std::mem::take(&mut self.claim_focus) || uncovered) {
            let focus = self.focus.clone();
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        if std::mem::take(&mut self.cursor_hide_pending) && window.is_window_active() {
            crate::stage::cursor::hide_until_moved(cx);
        }
        let mut content = div()
            .relative()
            .size_full()
            .children(bench::probe("trailer.stage"))
            // La vidéo ne paraît que là où rien n'est peint : du noir tant qu'elle n'a pas d'image.
            .when(!(playing && started), |content| content.bg(hex(STAGE_INK)))
            .when(playing, |content| {
                content.child(div().absolute().inset_0().child(video_slot(self.player.clone())))
            })
            .child(
                div()
                    .id("trailer-surface")
                    .absolute()
                    .inset_0()
                    .when(playing && started, |surface| {
                        surface.on_click(cx.listener(Self::on_surface_click))
                    }),
            );
        content = content.children(self.witness_layers(started, now, window, cx));
        content = content.children(self.waiting_layer(area, started, now, window, cx));
        // Les feux s'effacent avec les commandes, jamais avant la première image ni sur un échec.
        let dressed = playing && started;
        lights::show(
            window,
            if dressed {
                self.chrome.presence.level(now, 0)
            } else {
                1.0
            },
        );
        if playing && started {
            if self.chrome.presence.mounted(now) {
                content = content.child(self.chrome_layer(area, now, window, cx));
            }
        } else {
            if self.shown == Shown::Unavailable {
                content = content.child(self.unavailable_layer(cx));
            }
            content = content.child(self.top(1.0, px(0.0), window, cx));
        }
        content = content.children(lights::grip(window));
        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| window.focus(&this.focus, cx)),
            )
            .on_key_down(cx.listener(Self::on_key))
            .child(super::gestures::pointer_watch(cx.entity().downgrade()))
            .child(content)
    }
}
