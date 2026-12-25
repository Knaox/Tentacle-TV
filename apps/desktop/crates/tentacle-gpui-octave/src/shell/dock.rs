//! LA BARRE DE LECTURE (`.dock`) : une plaque de verre qui flotte au bas de la page, à ses couleurs, dense comme un menu —
//! on y LIT un titre et des heures, et des pochettes passent dessous. Le titre en cours à gauche, le transport, la vague du titre et ses heures, puis la file et le
//! volume. Une vue À ELLE : seule elle se redessine pendant la lecture, une fois par seconde.
use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::{bench, page, t};

use super::dock_fit::{DockFit, dock_fit};
use super::format_badge::format_badge;
use super::now_playing::{self, now_playing};
use super::range::{duration_label, range};
use super::transport::{round_button, transport};
use crate::components::cover_turn::{self, CoverTurn};
use crate::components::sound_wave::seek_wave;
use crate::player::actions;
use crate::player::runtime::{self, OctavePlayer};
use crate::player::state::Snapshot;
use crate::theme as oc;

/// Ce que la barre montre, hors de l'heure qui passe : les nouvelles du moteur qui n'y changent rien ne la
/// redessinent pas.
#[derive(Clone, PartialEq)]
pub struct Shown {
    snapshot: Snapshot,
    shuffle: bool,
    repeat: String,
    queue_open: bool,
    running: bool,
    queue: u64,
}

impl Shown {
    pub fn of(player: &OctavePlayer) -> Self {
        Self {
            snapshot: player.snapshot.clone(),
            shuffle: player.queue.shuffle,
            repeat: player.queue.repeat.clone(),
            queue_open: player.queue_open,
            running: player.running(),
            queue: player.queue_epoch,
        }
    }
}

pub struct Dock {
    player: Entity<OctavePlayer>,
    shown: Shown,
    /// L'endroit du titre au dernier dessin : un saut se voit tout de suite.
    at: f64,
    ticking: bool,
    cover: CoverTurn,
    _watching: Vec<Subscription>,
}

impl Dock {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watching = vec![
            cx.observe(&player, |dock, player, cx| {
                dock.keep_ticking(cx);
                let (now, at) = {
                    let player = player.read(cx);
                    (Shown::of(player), player.position_ms())
                };
                if now != dock.shown || (at - dock.at).abs() > 1500.0 {
                    dock.shown = now;
                    cx.notify();
                }
            }),
            // Une pochette arrivée, un cœur, un menu, un survol.
            crate::data::art::observe(cx),
            crate::data::likes::observe(cx),
            crate::components::track_menu::observe(cx),
            crate::components::fade::observe(cx),
        ];
        let shown = Shown::of(player.read(cx));
        let mut dock = Self {
            player,
            shown,
            at: 0.0,
            ticking: false,
            cover: CoverTurn::new(cx.entity_id(), "dock"),
            _watching: watching,
        };
        dock.keep_ticking(cx);
        dock
    }

    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |dock, cx| {
            loop {
                let Ok(wait) = dock.read_with(cx, |dock, cx| dock.player.read(cx).next_second()) else {
                    break;
                };
                cx.background_executor().timer(wait).await;
                let going = dock.update(cx, |dock, cx| {
                    let running = dock.player.read(cx).running();
                    dock.ticking = running;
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
}

/// Le bouton de la file d'attente ; allumé quand elle est ouverte.
pub fn queue_button(player: &Entity<OctavePlayer>, cx: &gpui::App) -> impl IntoElement + use<> {
    let open = player.read(cx).queue_open;
    let player = player.clone();
    let glyph = if open { Icon::PlaylistFill } else { Icon::Playlist };
    round_button("octave-queue", glyph, 18.0, open, true, t!("music:player.queue")).on_click(move |_, _, cx| {
        player.update(cx, |player, cx| {
            player.queue_open = !player.queue_open;
            cx.notify();
        })
    })
}

/// Le muet, et la glissière du volume si elle tient.
pub fn volume(id: &'static str, snapshot: &Snapshot, slider: Option<f32>) -> impl IntoElement + use<> {
    let shown = if snapshot.muted { 0.0 } else { snapshot.volume };
    let speaker = if shown == 0.0 {
        Icon::SpeakerX
    } else if shown < 0.5 {
        Icon::SpeakerLow
    } else {
        Icon::SpeakerHigh
    };
    let hint = t!(if snapshot.muted {
        "music:player.unmute"
    } else {
        "music:player.mute"
    });
    div()
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(
            round_button(
                gpui::SharedString::from(format!("{id}-mute")),
                speaker,
                18.0,
                false,
                true,
                hint,
            )
            .on_click(|_, _, cx| actions::simple("toggleMute", cx)),
        )
        .children(slider.map(|width| {
            div()
                .w(px(width))
                .mr(px(6.0))
                .child(range(id, shown as f32, false, |at, _, cx| {
                    actions::set_volume(f64::from(at), cx);
                }))
        }))
}

/// L'arrêt : la file se vide.
pub fn stop_button(id: &'static str) -> impl IntoElement {
    round_button(id, Icon::SquareFill, 14.0, false, true, t!("music:player.stop"))
        .on_click(|_, _, cx| actions::simple("clear", cx))
}

/// L'heure ou la durée, à la même place à chaque seconde.
pub fn clock(ms: Option<f64>, end: bool) -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .min_w(px(40.0))
        .when(!end, |clock| clock.justify_end())
        .text_size(px(13.5))
        .line_height(px(20.0))
        .text_color(oc::palette().base.text_tertiary)
        .child(duration_label(ms))
}

impl Dock {
    fn right(&self, fit: DockFit, cx: &mut Context<Self>) -> gpui::Div {
        let snapshot = &self.shown.snapshot;
        let has_track = snapshot.current.is_some();
        let availability = snapshot.current.as_ref().filter(|_| fit.meta).and_then(|track| {
            let from = &track.availability;
            crate::components::availability_mark::availability_mark("octave-dock-availability", from, false, true, cx)
        });
        let quality = snapshot.format.as_ref().filter(|_| fit.meta);
        let quality = quality.and_then(|format| format_badge(format, false, oc::palette().accent));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .children(availability)
            .children(quality.map(|quality| div().px_1().child(quality)))
            .children((has_track && fit.extra).then(|| super::crossfade_chip::crossfade_chip(false, cx)))
            .children((has_track && fit.extra).then(|| stop_button("octave-stop")))
            .child(queue_button(&self.player, cx))
            .child(volume("octave-volume", snapshot, fit.volume))
    }
}

impl Render for Dock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let player = self.player.read(cx);
        self.shown = Shown::of(player);
        let (position, duration) = (player.position_ms(), player.duration_ms());
        let next = player
            .queue
            .coming()
            .next()
            .and_then(|entry| entry.track.artwork_url.clone());
        self.at = position;
        let controls = transport(player, false);
        let width = f32::from(window.viewport_size().width - page::bleed() - oc::DOCK_SIDE * 2.0);
        let fit = dock_fit(width);
        let seed = self.shown.snapshot.current.as_ref().map(|track| track.key.clone());
        let wave = fit.wave.then(|| {
            div()
                .flex()
                .flex_grow(1.35)
                .flex_basis(px(0.0))
                .min_w_0()
                .items_center()
                .gap(px(10.0))
                .child(clock(Some(position), false))
                .child(div().flex_1().min_w_0().h(px(40.0)).child(seek_wave(
                    "octave-seek",
                    seed.as_deref().unwrap_or_default(),
                    (position, duration),
                    window,
                    cx,
                )))
                .child(clock(duration, true))
        });
        // À l'étroit : un filet au pied de la barre, du titre à son bout.
        let total = duration.unwrap_or(0.0);
        let thread = (!fit.wave && total > 0.0).then(|| {
            let seek = move |at: f32, _: &mut Window, cx: &mut gpui::App| actions::seek(f64::from(at) * total, cx);
            div()
                .absolute()
                .left(px(22.0))
                .right(px(22.0))
                .bottom(px(-9.0))
                .child(range("octave-seek", (position / total) as f32, false, seek))
        });
        let snapshot = self.shown.snapshot.clone();
        let art = snapshot.current.as_ref().and_then(|track| track.artwork_url.as_deref());
        self.cover.follow(art, now_playing::COVER, true, window, cx);
        if let Some(next) = next {
            cover_turn::warm(&next, now_playing::COVER, true, window, cx);
        }
        glass::surface("octave.dock", GlassSpec::bar().radius(24.0))
            .id("octave-dock")
            // Elle ARRÊTE le pointeur : un clic sur la vague ne lit pas aussi la rangée qui passe dessous.
            .occlude()
            .size_full()
            .children(bench::probe("octave-dock"))
            .plate(oc::RADIUS_DOCK, Grade::Deep)
            .shadow(oc::shadow_float())
            .text_color(oc::palette().base.text_primary)
            .child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .gap(px(if fit.wave { 20.0 } else { 12.0 }))
                    .pl(px(11.0))
                    .pr(px(14.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(now_playing(&snapshot, fit, &self.cover, cx)),
                    )
                    .child(div().flex_none().child(controls))
                    .children(wave)
                    .child(self.right(fit, cx)),
            )
            .children(thread)
    }
}
