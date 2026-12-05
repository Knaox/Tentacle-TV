//! L'ARBRE de la scène : le bandeau de la fenêtre, la place de la vidéo, la surface cliquable,
//! l'écran de chargement jusqu'à la première image, puis l'habillage (voiles, rond de sortie et
//! titre, barre, les deux capsules).

use std::time::Instant;

use gpui::{
    Context, DispatchPhase, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Render, ScrollEvent, Size, StatefulInteractiveElement, Styled, WeakEntity,
    Window, canvas, div, prelude::FluentBuilder, px, size,
};
use tentacle_core::playback::recovery::PlaybackOrigin;
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use super::input::bar_fraction;
use super::{PlayerStage, cursor};
use crate::chrome::row::{capsule_width, row, time};
use crate::chrome::scrim::{Hole, scrim};
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{CAPS_HEIGHT, EDGE, INLINE, NUDE_SHIFT, ORB, SCRIM_BOTTOM, SCRIM_TOP};
use crate::chrome::top::{Heading, heading, lead, local_mark, orb};
use crate::chrome::{View, volume};
use crate::session::WatchSession;
use crate::video::{Player, video_slot};

impl PlayerStage {
    /// L'état du lecteur et de la séance, lu une fois pour l'image.
    fn view(&self, area: Size<Pixels>, fullscreen: bool, cx: &Context<Self>) -> Option<View> {
        let playing = self.playing.as_ref()?;
        let player = playing.player.read(cx);
        let state = player.state();
        let session = playing.session.read(cx);
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok());
        let duration = state
            .duration_seconds
            .or(watch.and_then(|watch| watch.runtime_seconds))
            .unwrap_or(0.0);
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
        Some(View {
            size: area,
            heading: Heading::of(watch.map(|watch| &**watch), self.origin(cx) == PlaybackOrigin::Device),
            paused: state.paused,
            position,
            duration,
            buffered,
            volume: state.volume,
            muted: state.muted,
            fullscreen,
            has_previous: watch.is_some_and(|watch| watch.previous_episode.is_some()),
            has_next: watch.is_some_and(|watch| watch.next_episode.is_some()),
            has_settings: !session.ladder.is_empty()
                || watch.is_some_and(|watch| !watch.audio_tracks.is_empty() || !watch.subtitle_tracks.is_empty()),
            has_episodes: watch.is_some_and(|watch| watch.series_id.is_some()),
            subtitles_on: session.subtitle.is_some(),
            pip: player.supports_pip(),
            rate: state.rate,
        })
    }

    /// L'habillage : voiles, haut, barre et rangée — chaque forme à son rang d'apparition.
    fn chrome_layer(&self, view: &View, now: Instant, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let presence = self.chrome.presence;
        let level = |order: u32| presence.level(now, order);
        let shift = |order: u32| px(NUDE_SHIFT * (1.0 - level(order)));
        let scrub = self.chrome.scrub.map(|(fraction, _)| fraction);
        let lift = self.lift_level(self.chrome.hover.is_some() || scrub.is_some(), window, cx);
        let hover = self.chrome.hover.or(scrub);
        let hover = hover.map(|fraction| (fraction, f64::from(fraction) * view.duration));
        let bar = timeline(Timeline {
            width: view.size.width - INLINE * 2.0,
            progress: view.progress(scrub),
            buffered: view.buffered,
            lift,
            hover,
            frame: self.chrome.trick_frame.clone().filter(|_| hover.is_some()),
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
            stage.chrome.hover = Some(bar_fraction(event.position.x, window.viewport_size().width));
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
        );
        let position = scrub.map_or(view.position, |fraction| f64::from(fraction) * view.duration);
        // Les formes d'encre percent le voile (`scrimHoles`) : le rond, les deux capsules.
        let (edge, inline, width) = (f32::from(EDGE), f32::from(INLINE), f32::from(view.size.width));
        let orb_hole = Hole {
            x: inline,
            y: edge,
            width: f32::from(ORB),
            height: f32::from(ORB),
            radius: f32::from(ORB) / 2.0,
        };
        let caps_y = f32::from(SCRIM_BOTTOM) - edge - f32::from(CAPS_HEIGHT);
        let volume_open = self.chrome.volume_open || self.chrome.volume_drag;
        let right = capsule_width(view.right_buttons(), if volume_open { volume::SLOT } else { 0.0 });
        let caps = |x: f32, width: f32| Hole {
            x,
            y: caps_y,
            width,
            height: f32::from(CAPS_HEIGHT),
            radius: f32::from(CAPS_HEIGHT) / 2.0,
        };
        let caps_holes = [
            caps(inline, capsule_width(view.left_buttons(), 0.0)),
            caps(width - inline - right, right),
        ];
        div()
            .absolute()
            .inset_0()
            .child(scrim(view.size.width, SCRIM_TOP, true, level(0), &[orb_hole]).top_0())
            .child(scrim(view.size.width, SCRIM_BOTTOM, false, level(0), &caps_holes).bottom_0())
            .child(
                lead()
                    .absolute()
                    .top(EDGE + shift(2))
                    .left(INLINE)
                    .right(INLINE)
                    .opacity(level(2))
                    .child(
                        orb(window, cx)
                            .occlude()
                            .on_click(cx.listener(|stage, _, _, cx| stage.leave(cx))),
                    )
                    .child(heading(&view.heading, window, cx))
                    .child(div().flex_1())
                    .children(local_mark(&view.heading)),
            )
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
                            .child(time(position, view.duration, level(0)))
                            .child(div().flex_1())
                            .child(self.right_capsule(view, level(1), window, cx).relative().top(shift(1))),
                    ),
            )
            .children(self.panel_layers(view, window, cx))
    }
}

/// Le bandeau de la fenêtre (`.bandeau-hote`) : la référence le garde au-dessus du lecteur, hors
/// plein écran — `--surface-0`, « Tentacle TV » au centre (12 / 500, tertiaire), poignée de la fenêtre.
pub(crate) fn band() -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("player-band")
        .h(theme::BAND_HEIGHT)
        .w_full()
        .flex_none()
        // Hors macOS le bandeau est nul (le cadre du système porte le titre) : son texte ne
        // déborde pas sur la vidéo.
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .bg(p.surface_0)
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_tertiary)
        .child("Tentacle TV")
        .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
}

/// Le pointeur de TOUTE la fenêtre : un geste réveille les commandes et un glisser se suit même
/// au-dessus d'une forme qui prend les clics (une capsule, la barre) ou hors de la sienne — les
/// écoutes d'un élément, elles, se taisent sous une forme qui occulte.
fn pointer_watch(stage: WeakEntity<PlayerStage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = stage.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |stage, cx| stage.on_mouse_move(event, window, cx));
                }
            });
            // Un appui, la molette : une présence. En phase BULLE : l'encart arrête les siens.
            let on_down = stage.clone();
            window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    let _ = on_down.update(cx, |stage, cx| stage.still_activity(cx));
                }
            });
            let on_wheel = stage.clone();
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    let _ = on_wheel.update(cx, |stage, cx| stage.still_activity(cx));
                }
            });
            let on_up = stage.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = on_up.update(cx, |stage, cx| stage.on_mouse_up(event, window, cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

impl Render for PlayerStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(playing) = &self.playing else {
            return div();
        };
        let now = Instant::now();
        let fullscreen = window.is_fullscreen();
        let viewport = window.viewport_size();
        let band_height = if fullscreen { px(0.0) } else { theme::BAND_HEIGHT };
        let area = size(viewport.width, viewport.height - band_height);
        let (player, session): (Entity<Player>, Entity<WatchSession>) =
            (playing.player.clone(), playing.session.clone());
        let Some(view) = self.view(area, fullscreen, cx) else {
            return div();
        };
        let started = player.read(cx).state().started;
        self.keep_trick_sheets(window, cx);
        if !self.chrome.presence.settled(now) {
            window.request_animation_frame();
        }
        if std::mem::take(&mut self.fullscreen_due) && !fullscreen {
            window.toggle_fullscreen();
        }
        if std::mem::take(&mut self.cursor_hide_pending) && window.is_window_active() {
            cursor::hide_until_moved();
        }
        let mut content = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(div().absolute().inset_0().child(video_slot(player)))
            .child(
                div()
                    .id("player-surface")
                    .absolute()
                    .inset_0()
                    .on_click(cx.listener(Self::on_surface_click)),
            );
        content = content.children(self.witness_layers(started, now, window, cx));
        if let Some(problem) = self.problem_layer(&view, &session, cx) {
            // L'échec remplace l'attente : son écran, ses gestes (ou l'attente de son diagnostic).
            content = content.child(problem);
        } else if !started {
            // L'attente : opaque tant que la première image n'est pas là. Ensuite la scène ne
            // peint plus de fond : la vidéo paraît dessous.
            content = content.child(self.loading_layer(&view, &session, cx));
        } else if self.chrome.presence.mounted(now) {
            content = content.child(self.chrome_layer(&view, now, window, cx));
        }
        content = content.children(self.overlay_layers(started, now, window, cx));
        content = content.children(self.quality_notice_layer(window, cx));
        content = content.children(self.outage_notice_layer(window, cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(pointer_watch(cx.entity().downgrade()))
            .when(!fullscreen, |root| root.child(band()))
            .child(content)
    }
}
