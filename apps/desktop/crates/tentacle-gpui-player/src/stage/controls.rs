//! Les RONDS de la rangée, branchés sur les gestes de la scène. À gauche : lecture / pause, reculer,
//! avancer, puis l'épisode d'avant et celui d'après. À droite : la discussion du groupe, les épisodes,
//! les pistes, la qualité, la vitesse, le son (son curseur s'ouvre à GAUCHE du bouton, au survol), l'incrustation,
//! le plein écran.

use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement, Stateful,
    StatefulInteractiveElement, Window, prelude::FluentBuilder,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::{Icon, motion, t};

use super::PlayerStage;
use crate::chrome::buttons::{Tone, badge, dot, glyph, round, skip_glyph, sound_button, word};
use crate::chrome::quality::{format_rate, is_normal_rate};
use crate::chrome::row::{Tips, group};
use crate::chrome::tokens::{LIFT, ease_lift};
use crate::chrome::volume::{self, slider, volume_at};
use crate::chrome::{Panel, View};

impl PlayerStage {
    pub(super) fn left_group(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let (play, tip) = if view.paused {
            (Icon::PlayFill, t!("player:play"))
        } else {
            (Icon::PauseFill, t!("player:pause"))
        };
        let plain = Tone::Plain;
        group()
            .occlude()
            .child(
                round(window, cx, "play", glyph(play, plain), Some(tip.into()), plain)
                    .on_click(cx.listener(|stage, _, _, cx| stage.toggle_pause(cx))),
            )
            .child(
                round(
                    window,
                    cx,
                    "seek-back",
                    skip_glyph(Icon::SeekBackGlyph, 10),
                    Some(Tips::seek_back()),
                    plain,
                )
                .on_click(cx.listener(|stage, _, _, cx| stage.skip_by(-10.0, cx))),
            )
            .child(
                round(
                    window,
                    cx,
                    "seek-forward",
                    skip_glyph(Icon::SeekForwardGlyph, 30),
                    Some(Tips::seek_forward()),
                    plain,
                )
                .on_click(cx.listener(|stage, _, _, cx| stage.skip_by(30.0, cx))),
            )
            .when(view.has_previous, |row| {
                let glyph = glyph(Icon::SkipBackFill, plain);
                row.child(
                    round(window, cx, "previous", glyph, Some(Tips::previous()), plain)
                        .on_click(cx.listener(|stage, _, _, cx| stage.go_episode(false, cx))),
                )
            })
            .when(view.has_next, |row| {
                let glyph = glyph(Icon::SkipForwardFill, plain);
                row.child(
                    round(window, cx, "next", glyph, Some(Tips::next()), plain)
                        .on_click(cx.listener(|stage, _, _, cx| stage.go_episode(true, cx))),
                )
            })
    }

    /// Un rond qui ouvre un panneau : allumé tant qu'il est ouvert, et muet alors — l'infobulle couvrirait
    /// le panneau.
    fn opener(&self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.chrome.panel == Some(panel) && !(panel == Panel::Settings && self.shows_quality());
        let tone = Tone::open(open);
        let (id, which, tip) = match panel {
            Panel::Episodes => ("episodes", Icon::Queue, Tips::episodes()),
            Panel::Settings => ("tracks", Icon::Subtitles, Tips::tracks()),
            Panel::Speed => ("speed", Icon::Gauge, Tips::speed()),
        };
        round(window, cx, id, glyph(which, tone), (!open).then_some(tip), tone)
    }

    /// La qualité a son rond, qui dit celle qu'on regarde : il ouvre le menu à son onglet.
    fn quality_button(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = self.shows_quality();
        let tone = Tone::open(open);
        let face = match view.definition.clone() {
            Some(definition) => word(definition, tone).into_any_element(),
            None => glyph(Icon::SlidersHorizontal, tone).into_any_element(),
        };
        round(window, cx, "quality", face, (!open).then(Tips::quality), tone)
            .on_click(cx.listener(|stage, _, window, cx| stage.toggle_settings(true, window, cx)))
    }

    pub(super) fn right_group(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let plain = Tone::Plain;
        let corners = if view.fullscreen {
            Icon::CornersIn
        } else {
            Icon::CornersOut
        };
        group()
            .occlude()
            .when(bar::available(BarAction::GroupChat, cx), |row| {
                row.child(self.chat_button(window, cx))
            })
            .when(view.has_episodes, |row| {
                row.child(
                    self.opener(Panel::Episodes, window, cx)
                        .on_click(cx.listener(|stage, _, window, cx| stage.toggle_episodes(window, cx))),
                )
            })
            .when(view.has_tracks, |row| {
                row.child(
                    self.opener(Panel::Settings, window, cx)
                        // Des sous-titres sont affichés.
                        .when(
                            view.subtitles_on && self.chrome.panel != Some(Panel::Settings),
                            |button| button.child(dot()),
                        )
                        .on_click(cx.listener(|stage, _, window, cx| stage.toggle_settings(false, window, cx))),
                )
            })
            .when(view.has_quality, |row| row.child(self.quality_button(view, window, cx)))
            .child(
                self.opener(Panel::Speed, window, cx)
                    // La vitesse se lit sur le bouton, hors vitesse normale.
                    .when(!is_normal_rate(view.rate), |button| {
                        button.child(badge(format_rate(view.rate)))
                    })
                    .on_click(cx.listener(|stage, _, window, cx| stage.toggle_panel(Panel::Speed, window, cx))),
            )
            .child(self.volume_group(view, window, cx))
            .when(view.pip, |row| {
                let glyph = glyph(Icon::PictureInPicture, plain);
                row.child(
                    round(window, cx, "pip", glyph, Some(Tips::reduce()), plain)
                        .on_click(cx.listener(|stage, _, window, cx| stage.reduce(window, cx))),
                )
            })
            .child(
                round(
                    window,
                    cx,
                    "fullscreen",
                    glyph(corners, plain),
                    Some(Tips::fullscreen(view.fullscreen)),
                    plain,
                )
                .on_click(cx.listener(|stage, _, window, cx| stage.toggle_fullscreen(window, cx))),
            )
    }

    /// La discussion du groupe Watch Together : son panneau est à `tentacle-gpui-social`, qui dit s'il est
    /// ouvert et combien de messages attendent (`kit::bar`).
    fn chat_button(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let (open, unread) = (
            bar::is_open(BarAction::GroupChat, cx),
            bar::badge(BarAction::GroupChat, cx),
        );
        let tone = Tone::open(open);
        let icon = if unread > 0 {
            Icon::ChatCircleTextFill
        } else {
            Icon::ChatCircleText
        };
        round(window, cx, "chat", glyph(icon, tone), (!open).then(Tips::chat), tone)
            .when(unread > 0, |button| {
                button.child(badge(if unread > 9 {
                    "9+".to_owned()
                } else {
                    unread.to_string()
                }))
            })
            .on_click(cx.listener(|stage, _, window, cx| {
                stage.chrome.panel = None;
                bar::run(BarAction::GroupChat, None, window, cx);
                cx.notify();
            }))
    }

    /// Le son : le bouton et, au survol du groupe, son curseur.
    fn volume_group(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = view.muted || view.volume <= 0.0;
        let open = self.chrome.volume_open || self.chrome.volume_drag;
        let level = motion::transition("player-volume-open", open, LIFT, ease_lift(), window, cx);
        let slider = (level > 0.01).then(|| {
            let shown = if muted { 0.0 } else { view.volume };
            slider(shown, self.chrome.volume_bounds.clone())
                .id("player-volume-slider")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|stage, event: &MouseDownEvent, _, cx| {
                        stage.chrome.volume_drag = true;
                        let volume = volume_at(event.position.x, stage.chrome.volume_bounds.get());
                        stage.set_volume(volume, cx);
                        cx.stop_propagation();
                    }),
                )
        });
        let button = sound_button(view.volume, view.muted, Tips::mute(muted), window, cx)
            .on_click(cx.listener(|stage, _, _, cx| stage.toggle_mute(cx)));
        volume::group(level, slider, button)
            .id("player-volume")
            .on_hover(cx.listener(|stage, hovered: &bool, _, cx| {
                stage.chrome.volume_open = *hovered;
                cx.notify();
            }))
    }
}
