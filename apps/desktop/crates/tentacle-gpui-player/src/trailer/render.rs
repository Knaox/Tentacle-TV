//! L'ARBRE du lecteur de bande-annonce, calqué sur celui du lecteur (`stage/render.rs`) : le bandeau
//! de la fenêtre hors plein écran, la place de la vidéo, la surface cliquable, l'attente, puis
//! l'habillage — voiles, rond de sortie et en-tête, barre de progression, les deux capsules.
//! L'habillage du lecteur est le même en thème clair et sombre, avec ou sans verre (l'encre sur
//! l'image) : celui-ci aussi.

use std::time::Instant;

use gpui::{
    AnyElement, Context, DispatchPhase, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Render, Size, StatefulInteractiveElement, Styled, WeakEntity, Window, canvas,
    div, prelude::FluentBuilder, px, size,
};
use tentacle_gpui_kit::theme::{self, hex};
use tentacle_gpui_kit::{bench, motion};

use super::controls::{Controls, LEFT_BUTTONS, RIGHT_BUTTONS};
use super::stage::{Shown, TrailerStage};
use crate::chrome::flash::{FLASH, SKIP_BADGE, playback_badge, skip_badge};
use crate::chrome::row::{capsule_width, row, time};
use crate::chrome::scrim::{Hole, scrim};
use crate::chrome::settle::settle;
use crate::chrome::spinner::spinner;
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{CAPS_HEIGHT, EDGE, INLINE, NUDE_SHIFT, ORB, SCRIM_BOTTOM, SCRIM_TOP, SETTLE};
use crate::chrome::top::{Heading, heading, lead, orb};
use crate::chrome::volume;
use crate::stage::input::bar_fraction;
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
            .top(EDGE + shift)
            .left(INLINE)
            .right(INLINE)
            .opacity(level)
            .child(
                orb(window, cx)
                    .occlude()
                    .children(bench::probe("trailer.close"))
                    .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
            )
            .child(div().flex_1().min_w_0().child(heading(&self.heading(), window, cx)))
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
        let shift = |order: u32| px(NUDE_SHIFT * (1.0 - level(order)));
        let scrub = self.chrome.scrub.map(|(fraction, _)| fraction);
        let lifted = self.chrome.hover.is_some() || scrub.is_some();
        let lift = motion::transition("trailer-lift", lifted, SETTLE, settle(), window, cx);
        let hover = self.chrome.hover.or(scrub);
        let progress = match scrub {
            Some(fraction) => fraction.clamp(0.0, 1.0),
            None if duration > 0.0 => (position / duration).clamp(0.0, 1.0) as f32,
            None => 0.0,
        };
        let bar = timeline(Timeline {
            width: area.width - INLINE * 2.0,
            progress,
            buffered,
            lift,
            hover: hover.map(|fraction| (fraction, f64::from(fraction) * duration)),
            frame: None,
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
            this.chrome.hover = Some(bar_fraction(event.position.x, window.viewport_size().width));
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
        // Les formes d'encre percent le voile, comme dans le lecteur : le rond, les deux capsules.
        let (edge, inline, width) = (f32::from(EDGE), f32::from(INLINE), f32::from(area.width));
        let orb_hole = Hole {
            x: inline,
            y: edge,
            width: f32::from(ORB),
            height: f32::from(ORB),
            radius: f32::from(ORB) / 2.0,
        };
        let caps_y = f32::from(SCRIM_BOTTOM) - edge - f32::from(CAPS_HEIGHT);
        let slot = if self.volume_open() { volume::SLOT } else { 0.0 };
        let right = capsule_width(RIGHT_BUTTONS, slot);
        let caps = |x: f32, width: f32| Hole {
            x,
            y: caps_y,
            width,
            height: f32::from(CAPS_HEIGHT),
            radius: f32::from(CAPS_HEIGHT) / 2.0,
        };
        let holes = [
            caps(inline, capsule_width(LEFT_BUTTONS, 0.0)),
            caps(width - inline - right, right),
        ];
        div()
            .absolute()
            .inset_0()
            .child(scrim(area.width, SCRIM_TOP, true, level(0), &[orb_hole]).top_0())
            .child(scrim(area.width, SCRIM_BOTTOM, false, level(0), &holes).bottom_0())
            .child(self.top(level(2), shift(2), window, cx))
            .child(
                div()
                    .absolute()
                    .left(INLINE)
                    .right(INLINE)
                    .bottom(EDGE)
                    .child(div().relative().top(shift(1)).opacity(level(1)).child(bar))
                    .child(
                        row()
                            .child(self.left_capsule(view, level(0), window, cx).relative().top(shift(0)))
                            .child(time(shown_position, duration, level(0)))
                            .child(div().flex_1())
                            .child(self.right_capsule(view, level(1), window, cx).relative().top(shift(1))),
                    ),
            )
            .into_any_element()
    }

    /// Les témoins du lecteur : l'anneau d'attente, lecture / pause et son au centre, la pilule de saut.
    fn witness_layers(
        &mut self,
        started: bool,
        now: Instant,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let mut layers = Vec::new();
        let buffering = self.player.read(cx).state().buffering;
        let waiting = self.shown == Shown::Loading || (self.shown == Shown::Playing && !started);
        if waiting || (started && buffering) {
            layers.push(spinner().into_any_element());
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

/// Le pointeur de toute la fenêtre : un geste réveille les commandes, un glisser se suit même hors
/// de la barre ou du curseur (les écoutes d'un élément se taisent sous une forme qui occulte).
fn pointer_watch(stage: WeakEntity<TrailerStage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = stage.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |stage, cx| stage.on_mouse_move(event, window, cx));
                }
            });
            let on_up = stage.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = on_up.update(cx, |stage, cx| stage.on_mouse_up(cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

impl Render for TrailerStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let fullscreen = window.is_fullscreen();
        let viewport = window.viewport_size();
        let band_height = if fullscreen { px(0.0) } else { theme::BAND_HEIGHT };
        let area = size(viewport.width, viewport.height - band_height);
        let started = self.player.read(cx).state().started;
        let playing = self.shown == Shown::Playing;
        if !self.chrome.presence.settled(now) {
            window.request_animation_frame();
        }
        // Le clavier revient à la scène quand personne ne l'a (une fenêtre par-dessus s'est fermée).
        if window.focused(cx).is_none() {
            let focus = self.focus.clone();
            window.defer(cx, move |window, cx| window.focus(&focus, cx));
        }
        if std::mem::take(&mut self.cursor_hide_pending) && window.is_window_active() {
            crate::stage::cursor::hide_until_moved();
        }
        let mut content = div()
            .relative()
            .flex_1()
            .min_h_0()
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
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| window.focus(&this.focus, cx)),
            )
            .on_key_down(cx.listener(Self::on_key))
            .child(pointer_watch(cx.entity().downgrade()))
            .when(!fullscreen, |root| root.child(crate::stage::render::band()))
            .child(content)
    }
}
