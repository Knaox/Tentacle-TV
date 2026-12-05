//! Les COMMANDES du lecteur de bande-annonce, faites des pièces de l'habillage du lecteur
//! (`chrome/` : boutons d'encre, capsules, curseur du volume, rond de sortie, en-tête) — rien n'est
//! redessiné ici, seulement composé : à gauche reculer de 10 s, lecture / pause, avancer de 10 s ;
//! à droite le son (son curseur se déplie au survol, ou un instant après un pas au clavier) et le
//! plein écran. Rien de ce qui n'a pas de sens pour une bande-annonce : ni pistes, ni qualité, ni
//! vitesse, ni épisodes, ni incrustation. En haut, à droite de l'en-tête : le choix des vidéos du
//! titre quand il y en a plusieurs, et « Ouvrir sur YouTube ».

use std::time::Instant;

use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::gestures::VOLUME_NUDGE;
use super::stage::TrailerStage;
use crate::chrome::buttons::{Tone, caps_button, glyph, skip_glyph};
use crate::chrome::row::{Tips, capsule, volume_icon};
use crate::chrome::tokens::{fg, fg_2, ink, ink_solid, veil_main};
use crate::chrome::top::lift_shadow;
use crate::chrome::volume::{slider, volume_at};

/// Le nombre de boutons de chaque capsule (les trous du voile s'y règlent).
pub(crate) const LEFT_BUTTONS: usize = 3;
pub(crate) const RIGHT_BUTTONS: usize = 2;

/// Ce que les commandes montrent de la vidéo, lu une fois par image.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Controls {
    pub paused: bool,
    pub volume: f64,
    pub muted: bool,
    pub fullscreen: bool,
}

/// Une pastille d'encre du haut (choix d'une vidéo, lien externe) : 30 px, 12 / 500, l'encre des
/// capsules, plus pleine au survol ; la vidéo qui joue porte le voile clair du bouton ouvert.
pub(crate) fn ink_chip(id: impl Into<gpui::ElementId>, label: SharedString, current: bool) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.0))
        .h(px(30.0))
        .max_w(px(260.0))
        .px(px(12.0))
        .rounded_full()
        .bg(if current { veil_main() } else { ink() })
        .when(!current, |chip| chip.hover(|style| style.bg(ink_solid())))
        .shadow(lift_shadow())
        .cursor_pointer()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(if current { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM })
        .text_color(if current { fg() } else { fg_2() })
        .child(div().min_w_0().truncate().child(label))
}

/// Une action de l'écran « indisponible » : 44 px, l'encre des capsules, 14 / 600.
pub(crate) fn ink_action(id: &'static str, glyph_icon: Icon, label: SharedString) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .min_h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .pl(px(16.0))
        .pr(px(20.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .hover(|style| style.bg(ink_solid()))
        .shadow(lift_shadow())
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(fg())
        .child(icon(glyph_icon, px(18.0), fg()))
        .child(label)
        .children(bench::probe(format!("trailer.{id}")))
}

impl TrailerStage {
    /// Les pastilles du haut : les vidéos du titre (s'il y en a plusieurs), puis le lien externe.
    pub(crate) fn top_chips(&self, cx: &mut Context<Self>) -> Div {
        let mut chips = div().flex_none().flex().items_center().gap(px(8.0));
        if self.choices.len() > 1 {
            for (rank, choice) in self.choices.iter().enumerate() {
                let label: SharedString = if choice.name.trim().is_empty() {
                    format!("{} {}", t!("common:trailer"), rank + 1).into()
                } else {
                    choice.name.clone().into()
                };
                chips = chips.child(
                    ink_chip(("trailer-pick", rank), label, rank == self.index).on_click(cx.listener(
                        move |this, _, window, cx| {
                            if this.index != rank {
                                this.play(rank, window, cx);
                            }
                        },
                    )),
                );
            }
        }
        if let Some(url) = self.public_link() {
            chips = chips.child(
                ink_chip("trailer-external", t!("common:openOnYoutube").into(), false)
                    .child(icon(Icon::ArrowSquareOut, px(14.0), fg_2()))
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        }
        chips
    }

    pub(crate) fn left_capsule(
        &self,
        view: Controls,
        opacity: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (play, tip) = if view.paused {
            (Icon::PlayFill, t!("player:play"))
        } else {
            (Icon::PauseFill, t!("player:pause"))
        };
        let skip = super::keys::SKIP_SECONDS;
        capsule(opacity)
            .occlude()
            .child(
                caps_button(
                    window,
                    cx,
                    "seek-back",
                    skip_glyph(Icon::SeekBackGlyph, skip as u32),
                    Some(Tips::seek_back()),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.skip_by(-skip, cx))),
            )
            .child(
                caps_button(window, cx, "play", glyph(play), Some(tip.into()), Tone::Main)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
            )
            .child(
                caps_button(
                    window,
                    cx,
                    "seek-forward",
                    skip_glyph(Icon::SeekForwardGlyph, skip as u32),
                    Some(t!("player:seekForwardBy", seconds = skip as u32).into()),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.skip_by(skip, cx))),
            )
    }

    /// Le curseur du volume est déplié : survol, glisser, ou un pas récent au clavier.
    pub(crate) fn volume_open(&self) -> bool {
        let nudged = self
            .volume_nudged
            .is_some_and(|at| Instant::now().saturating_duration_since(at) < VOLUME_NUDGE);
        self.chrome.volume_open || self.chrome.volume_drag || nudged
    }

    pub(crate) fn right_capsule(
        &self,
        view: Controls,
        opacity: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let muted = view.muted || view.volume <= 0.0;
        let fullscreen = if view.fullscreen {
            Icon::CornersIn
        } else {
            Icon::CornersOut
        };
        let shown = if muted { 0.0 } else { view.volume };
        let volume = div()
            .id("trailer-volume")
            .flex()
            .items_center()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.chrome.volume_open = *hovered;
                cx.notify();
            }))
            .when(self.volume_open(), |group| {
                group.child(
                    slider(shown, self.chrome.volume_bounds.clone())
                        .id("trailer-volume-slider")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                this.chrome.volume_drag = true;
                                let volume = volume_at(event.position.x, this.chrome.volume_bounds.get());
                                this.set_volume(volume, cx);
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
                    Some(format!("{} (M)", Tips::mute(muted)).into()),
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, _, cx| this.toggle_mute(cx))),
            );
        capsule(opacity).occlude().child(volume).child(
            caps_button(
                window,
                cx,
                "fullscreen",
                glyph(fullscreen),
                Some(Tips::fullscreen(view.fullscreen)),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| this.toggle_fullscreen(window, cx))),
        )
    }

    /// Pas de flux : le message, « Réessayer » et, s'il y a une adresse, le lien externe.
    pub(crate) fn unavailable_layer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let link = self.public_link();
        let message = if link.is_some() {
            t!("common:trailerUnavailable")
        } else {
            t!("common:trailerUnavailableShort")
        };
        let mut actions = div()
            .mt(px(24.0))
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(12.0))
            .child(
                ink_action("retry", Icon::ArrowClockwiseBold, t!("common:retry").into()).on_click(cx.listener(
                    |this, _, window, cx| {
                        let index = this.index;
                        this.play(index, window, cx);
                    },
                )),
            );
        if let Some(url) = link {
            actions = actions.child(
                ink_action("external", Icon::ArrowSquareOut, t!("common:openOnYoutube").into())
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        }
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(px(48.0))
            .children(bench::probe("trailer.unavailable"))
            .child(icon(Icon::FilmSlate, px(48.0), fg_2()))
            .child(
                div()
                    .mt(px(16.0))
                    .max_w(px(520.0))
                    .text_center()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(fg())
                    .child(message),
            )
            .child(actions)
    }
}
