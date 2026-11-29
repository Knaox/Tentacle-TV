//! La barre de lecture, le « dock » — `shell/PlayerBar.tsx` : une capsule de verre sombre qui
//! FLOTTE au-dessus des pages (la page défile dessous), TOUJOURS sombre (la nuit d'Octave). Le
//! titre en cours à gauche, transport et progression au centre, l'arrêt, la file et le volume à
//! droite. Une vue À ELLE : seule elle se redessine pendant la lecture (la progression glisse).

use std::time::Duration;

use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::dock_fit::dock_fit;
use super::format_badge::format_badge;
use super::now_playing::now_playing;
use super::range::{Fill, range, seek_row};
use super::transport::{round_button, transport};
use crate::player::actions;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;

/// Entre deux nouvelles du moteur, la progression avance à ce pas (la barre glisse, l'heure suit).
const TICK: Duration = Duration::from_millis(250);

pub struct Dock {
    player: Entity<OctavePlayer>,
    ticking: bool,
    _player: Subscription,
}

impl Dock {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |dock, _, cx| {
            dock.keep_ticking(cx);
            cx.notify();
        });
        let mut dock = Self {
            player,
            ticking: false,
            _player: watch,
        };
        dock.keep_ticking(cx);
        dock
    }

    /// Tant que la lecture court, la vue se redessine au pas `TICK` (et rien au repos).
    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || !self.player.read(cx).running() {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |dock, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let running = dock
                    .update(cx, |dock, cx| {
                        cx.notify();
                        dock.player.read(cx).running()
                    })
                    .unwrap_or(false);
                if !running {
                    let _ = dock.update(cx, |dock, _| dock.ticking = false);
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for Dock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `.octave-night` : tout ce que le dock pose lit les jetons de la nuit (`oc::here`).
        oc::in_night(|| self.build(window, cx))
    }
}

impl Dock {
    fn build(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let night = oc::night();
        let player = self.player.read(cx);
        let position = player.position_ms();
        let duration = player.duration_ms();
        let has_track = player.snapshot.current.is_some();
        let (volume, muted) = (player.snapshot.volume, player.snapshot.muted);
        let shown_volume = if muted { 0.0 } else { volume };
        let queue_open = player.queue_open;
        let speaker = if shown_volume == 0.0 {
            Icon::SpeakerX
        } else if shown_volume < 0.5 {
            Icon::SpeakerLow
        } else {
            Icon::SpeakerHigh
        };
        // La colonne du centre : la fenêtre moins le rail et, file ouverte, son îlot (340 + 8).
        let zone = f32::from(window.viewport_size().width)
            - f32::from(oc::SIDEBAR_WIDTH)
            - if queue_open {
                f32::from(oc::QUEUE_WIDTH) + 8.0
            } else {
                0.0
            };
        let fit = dock_fit(zone);
        let snapshot = player.snapshot.clone();
        let left = now_playing(&snapshot, fit, cx);
        let quality = snapshot
            .format
            .as_ref()
            .filter(|_| fit.meta)
            .and_then(|format| format_badge(format, !fit.quality_label, night.accent));
        let middle = div()
            .flex()
            .flex_col()
            .min_w_0()
            .items_center()
            .child(transport(self.player.read(cx), false))
            .child(seek_row("octave-seek", position, duration));
        let player_entity = self.player.clone();
        let right = div()
            .flex()
            .min_w_0()
            .items_center()
            .justify_end()
            .gap(px(6.0))
            // D'où vient le titre : dans la bibliothèque (le ton de réussite), prêt, en attente… (`AvailabilityMark`).
            .children(snapshot.current.as_ref().filter(|_| fit.meta).and_then(|track| {
                crate::components::availability_mark::availability_mark(
                    "octave-dock-availability",
                    &track.availability,
                    false,
                    true,
                    cx,
                )
            }))
            .children(quality)
            .children(
                fit.extra
                    .then(|| super::crossfade_chip::crossfade_chip(fit.crossfade_label, cx)),
            )
            .children((has_track && fit.extra).then(|| {
                round_button(
                    "octave-stop",
                    Icon::SquareFill,
                    14.0,
                    false,
                    true,
                    t!("music:player.stop"),
                )
                .on_click(|_, _, cx| actions::simple("clear", cx))
            }))
            .child(
                round_button(
                    "octave-queue",
                    if queue_open { Icon::PlaylistFill } else { Icon::Playlist },
                    18.0,
                    queue_open,
                    true,
                    t!("music:player.queue"),
                )
                .on_click(move |_, _, cx| {
                    player_entity.update(cx, |player, cx| {
                        player.queue_open = !player.queue_open;
                        cx.notify();
                    })
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        round_button(
                            "octave-mute",
                            speaker,
                            18.0,
                            false,
                            true,
                            t!(if muted {
                                "music:player.unmute"
                            } else {
                                "music:player.mute"
                            }),
                        )
                        .on_click(|_, _, cx| actions::simple("toggleMute", cx)),
                    )
                    .children(fit.volume.map(|width| {
                        div().w(px(width)).child(range(
                            "octave-volume",
                            Fill::Volume,
                            shown_volume as f32,
                            false,
                            |at, _, cx| actions::set_volume(f64::from(at), cx),
                        ))
                    })),
            );
        // La zone ne prend pas les clics : la page reste cliquable autour du dock.
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .px(oc::DOCK_INSET)
            .pb(oc::DOCK_INSET)
            .flex()
            .justify_center()
            .child(
                // Le verre de la maquette, ton sombre forcé (`PlayerBar` : `material: "pane"`, `tone: "dark"`) ;
                // verre coupé, l'habit d'avant : l'encre de nuit, son ombre.
                tentacle_gpui_kit::glass::surface("octave.dock", tentacle_gpui_kit::glass::GlassSpec::bar().dark())
                    // Le dock ARRÊTE le pointeur : un clic sur la barre de progression ne lit pas aussi la rangée de la
                    // page qui passe dessous (le dock flotte au-dessus d'elle).
                    .occlude()
                    .flex()
                    .items_center()
                    .gap_4()
                    .px_3()
                    .w_full()
                    .max_w(oc::DOCK_MAX)
                    .h(oc::DOCK_HEIGHT)
                    .rounded(oc::RADIUS_DOCK)
                    .bg(night.dock_bg)
                    .shadow(oc::dock_shadow())
                    // Trois colonnes égales ; à l'étroit, `auto · 1fr · 84px` (puis `36px`).
                    .child(match fit.aside_fixed {
                        Some(_) => div().flex_none().min_w_0().child(left),
                        None => div().flex_1().min_w_0().child(left),
                    })
                    .child(div().flex_1().min_w_0().child(middle))
                    .child(match fit.aside_fixed {
                        Some(width) => div().w(px(width)).flex_none().min_w_0().child(right),
                        None => div().flex_1().min_w_0().child(right),
                    }),
            )
    }
}
