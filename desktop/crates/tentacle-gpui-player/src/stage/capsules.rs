//! Les deux CAPSULES de la rangée, branchées sur les gestes de la scène : à gauche épisode
//! précédent, reculer, lecture / pause, avancer, épisode suivant ; à droite le volume (son curseur
//! se déplie à GAUCHE du bouton, au survol), la vitesse, les épisodes, les paramètres,
//! l'incrustation, le plein écran.

use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder,
};
use tentacle_gpui_kit::Icon;

use super::PlayerStage;
use crate::chrome::buttons::{Tone, caps_button, dot, glyph, rate_badge, skip_glyph};
use crate::chrome::quality::is_normal_rate;
use crate::chrome::row::{Tips, capsule, volume_icon};
use crate::chrome::volume::{slider, volume_at};
use crate::chrome::{Panel, View};

impl PlayerStage {
    pub(super) fn left_capsule(&self, view: &View, opacity: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let play = if view.paused { Icon::PlayFill } else { Icon::PauseFill };
        capsule(opacity)
            .occlude()
            .when(view.has_previous, |caps| {
                caps.child(
                    caps_button(
                        window,
                        cx,
                        "previous",
                        glyph(Icon::SkipBackFill),
                        Some(Tips::previous()),
                        Tone::Plain,
                    )
                    .on_click(cx.listener(|stage, _, _, cx| stage.go_episode(false, cx))),
                )
            })
            .child(
                caps_button(
                    window,
                    cx,
                    "seek-back",
                    skip_glyph(Icon::SeekBackGlyph, 10),
                    Some(Tips::seek_back()),
                    Tone::Plain,
                )
                .on_click(cx.listener(|stage, _, _, cx| stage.skip_by(-10.0, cx))),
            )
            .child(
                caps_button(window, cx, "play", glyph(play), None, Tone::Main)
                    .on_click(cx.listener(|stage, _, _, cx| stage.toggle_pause(cx))),
            )
            .child(
                caps_button(
                    window,
                    cx,
                    "seek-forward",
                    skip_glyph(Icon::SeekForwardGlyph, 30),
                    Some(Tips::seek_forward()),
                    Tone::Plain,
                )
                .on_click(cx.listener(|stage, _, _, cx| stage.skip_by(30.0, cx))),
            )
            .when(view.has_next, |caps| {
                caps.child(
                    caps_button(
                        window,
                        cx,
                        "next",
                        glyph(Icon::SkipForwardFill),
                        Some(Tips::next()),
                        Tone::Plain,
                    )
                    .on_click(cx.listener(|stage, _, _, cx| stage.go_episode(true, cx))),
                )
            })
    }

    pub(super) fn right_capsule(&self, view: &View, opacity: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let open = |panel: Panel| {
            if self.chrome.panel == Some(panel) {
                Tone::Open
            } else {
                Tone::Plain
            }
        };
        let muted = view.muted || view.volume <= 0.0;
        let fullscreen = if view.fullscreen {
            Icon::CornersIn
        } else {
            Icon::CornersOut
        };
        capsule(opacity)
            .occlude()
            .child(self.volume_group(view, muted, window, cx))
            .child(
                caps_button(
                    window,
                    cx,
                    "speed",
                    glyph(Icon::Gauge),
                    Some(Tips::speed()),
                    open(Panel::Speed),
                )
                // La pastille du taux : seulement hors vitesse normale.
                .when(!is_normal_rate(view.rate), |button| button.child(rate_badge(view.rate)))
                .on_click(cx.listener(|stage, _, _, cx| stage.toggle_panel(Panel::Speed, cx))),
            )
            .when(view.has_episodes, |caps| {
                caps.child(
                    caps_button(
                        window,
                        cx,
                        "episodes",
                        glyph(Icon::Queue),
                        Some(Tips::episodes()),
                        open(Panel::Episodes),
                    )
                    .on_click(cx.listener(|stage, _, _, cx| stage.toggle_episodes(cx))),
                )
            })
            .when(view.has_settings, |caps| {
                caps.child(
                    caps_button(
                        window,
                        cx,
                        "settings",
                        glyph(Icon::SlidersHorizontal),
                        Some(Tips::settings()),
                        open(Panel::Settings),
                    )
                    // `.lgp-dot` : des sous-titres sont affichés.
                    .when(view.subtitles_on, |button| button.child(dot()))
                    .on_click(cx.listener(|stage, _, _, cx| stage.toggle_panel(Panel::Settings, cx))),
                )
            })
            .when(view.pip, |caps| {
                caps.child(
                    caps_button(
                        window,
                        cx,
                        "pip",
                        glyph(Icon::PictureInPicture),
                        Some(Tips::reduce()),
                        Tone::Plain,
                    )
                    .on_click(cx.listener(|stage, _, window, cx| stage.reduce(window, cx))),
                )
            })
            .child(
                caps_button(
                    window,
                    cx,
                    "fullscreen",
                    glyph(fullscreen),
                    Some(Tips::fullscreen(view.fullscreen)),
                    Tone::Plain,
                )
                .on_click(cx.listener(|stage, _, window, cx| stage.toggle_fullscreen(window, cx))),
            )
    }

    /// `.lgp-volume` : le bouton du son et, déplié au survol, son curseur À GAUCHE (le bouton
    /// reste sous le pointeur).
    fn volume_group(&self, view: &View, muted: bool, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.chrome.volume_open || self.chrome.volume_drag;
        let shown = if muted { 0.0 } else { view.volume };
        div()
            .id("player-volume")
            .flex()
            .items_center()
            .on_hover(cx.listener(|stage, hovered: &bool, _, cx| {
                stage.chrome.volume_open = *hovered;
                cx.notify();
            }))
            .when(open, |group| {
                group.child(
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
                        ),
                )
            })
            .child(
                caps_button(
                    window,
                    cx,
                    "mute",
                    glyph(volume_icon(view.volume, view.muted)),
                    Some(Tips::mute(muted)),
                    Tone::Plain,
                )
                .on_click(cx.listener(|stage, _, _, cx| stage.toggle_mute(cx))),
            )
    }
}
