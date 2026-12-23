//! Les COMMANDES du lecteur de bande-annonce, faites des pièces de l'habillage du lecteur (`chrome/` : ronds
//! d'encre, curseur du volume, retour, en-tête) — rien n'est redessiné ici, seulement composé : à gauche
//! lecture / pause, reculer de 10 s, avancer de 10 s ; à droite le son (son curseur se déplie au survol, ou un
//! instant après un pas au clavier) et le plein écran. Rien de ce qui n'a pas de sens pour une bande-annonce :
//! ni pistes, ni qualité, ni vitesse, ni épisodes, ni incrustation. En haut, à droite de l'en-tête : le choix
//! des vidéos du titre quand il y en a plusieurs, et « Ouvrir sur YouTube ».

use std::time::Instant;

use gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;
use tentacle_gpui_kit::{Icon, bench, icon, motion, t};

use super::gestures::VOLUME_NUDGE;
use super::stage::TrailerStage;
use crate::chrome::buttons::{Tone, glyph, pill, round, skip_glyph, sound_button};
use crate::chrome::row::{Tips, group};
use crate::chrome::tokens::{LIFT, ease_lift, fg, fg_2, ink, ink_hover, on_white};
use crate::chrome::volume::{self, slider, volume_at};

/// Ce que les commandes montrent de la vidéo, lu une fois par image.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Controls {
    pub paused: bool,
    pub volume: f64,
    pub muted: bool,
    pub fullscreen: bool,
}

/// Une pastille d'encre du haut (choix d'une vidéo, lien externe) : 36 points ; la vidéo qui joue
/// s'inverse, comme une puce choisie.
pub(crate) fn ink_chip(id: impl Into<gpui::ElementId>, label: SharedString, current: bool) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(7.0))
        .h(px(36.0))
        .max_w(px(260.0))
        .px(px(15.0))
        .rounded_full()
        .bg(if current { fg() } else { ink() })
        .when(!current, |chip| chip.hover(|style| style.bg(ink_hover())))
        .cursor_pointer()
        .text_size(px(13.5))
        .line_height(px(18.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(if current { on_white() } else { fg_2() })
        .child(div().min_w_0().truncate().child(label))
}

/// Une action de l'écran « indisponible » : la pilule du lecteur, son icône et son mot.
fn action(id: &'static str, glyph_icon: Icon, label: SharedString, primary: bool) -> gpui::Stateful<Div> {
    let color = if primary { on_white() } else { fg() };
    let content = div()
        .flex()
        .items_center()
        .gap(px(9.0))
        .child(icon(glyph_icon, px(18.0), color))
        .child(label);
    pill(div().id(id), content, primary).children(bench::probe(format!("trailer.{id}")))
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

    pub(crate) fn left_group(&self, view: Controls, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let (play, tip) = if view.paused {
            (Icon::PlayFill, t!("player:play"))
        } else {
            (Icon::PauseFill, t!("player:pause"))
        };
        let (skip, plain) = (super::keys::SKIP_SECONDS, Tone::Plain);
        let arc = |which: Icon| skip_glyph(which, skip as u32);
        let forward = t!("player:seekForwardBy", seconds = skip as u32).into();
        group()
            .occlude()
            .child(
                round(window, cx, "play", glyph(play, plain), Some(tip.into()), plain)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
            )
            .child(
                round(
                    window,
                    cx,
                    "seek-back",
                    arc(Icon::SeekBackGlyph),
                    Some(Tips::seek_back()),
                    plain,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.skip_by(-skip, cx))),
            )
            .child(
                round(
                    window,
                    cx,
                    "seek-forward",
                    arc(Icon::SeekForwardGlyph),
                    Some(forward),
                    plain,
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

    pub(crate) fn right_group(&self, view: Controls, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let corners = if view.fullscreen {
            Icon::CornersIn
        } else {
            Icon::CornersOut
        };
        let level = motion::transition("trailer-volume-open", self.volume_open(), LIFT, ease_lift(), window, cx);
        let slider = (level > 0.01).then(|| {
            let shown = if view.muted { 0.0 } else { view.volume };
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
                )
        });
        let tip = format!("{} (M)", Tips::mute(view.muted || view.volume <= 0.0));
        let button = sound_button(view.volume, view.muted, tip.into(), window, cx)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_mute(cx)));
        let sound = volume::group(level, slider, button)
            .id("trailer-volume")
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.chrome.volume_open = *hovered;
                cx.notify();
            }));
        group().occlude().child(sound).child(
            round(
                window,
                cx,
                "fullscreen",
                glyph(corners, Tone::Plain),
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
            .gap(px(8.0))
            .child(
                action("retry", Icon::ArrowClockwiseBold, t!("common:retry").into(), true).on_click(cx.listener(
                    |this, _, window, cx| {
                        let index = this.index;
                        this.play(index, window, cx);
                    },
                )),
            );
        if let Some(url) = link {
            actions = actions.child(
                action(
                    "external",
                    Icon::ArrowSquareOut,
                    t!("common:openOnYoutube").into(),
                    false,
                )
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
                    .text_size(px(17.0))
                    .line_height(px(25.0))
                    .text_color(fg())
                    .child(message),
            )
            .child(actions)
    }
}
