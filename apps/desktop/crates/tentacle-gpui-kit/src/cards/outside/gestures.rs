//! LES GESTES d'un titre hors bibliothèque, là où une carte pose les siens : le plateau d'une affiche de grille ou
//! le volet de la carte ouverte. L'ordre et les mots sont ceux de l'hôte.
use gpui::{AnyElement, App, Context, Div, Entity, IntoElement, ParentElement, Window, div, prelude::*, px, size};

use super::{OutsideAct, OutsideFace, OutsideGesture};
use crate::cards::frame::Scale;
use crate::cards::hover_group::yielding;
use crate::cards::keep_mark::in_flight_dot;
use crate::cards::markers::{on_accent_ink, on_media_accent};
use crate::cards::open::flap::{FlapParts, PAD};
use crate::cards::open::gestures::{Lead, RoundAct, lay};
use crate::cards::preview::controls;
use crate::cards::stars::{hover_stars, stars_in};
use crate::cards::tray::{Click, TrayAction, TraySize, capsule, trailer_button};
use crate::cards::tray_button::{Look, Tone, tray_button};
use crate::cards::tray_fit::tray_fit;
use crate::cards::{TitleCard, card_title};
use crate::theme;

/// Le geste rendu à l'hôte.
fn click(card: &Entity<TitleCard>, gesture: &OutsideGesture) -> Click {
    let (card, id) = (card.clone(), gesture.id.clone());
    Box::new(move |_, _: &mut Window, cx: &mut App| {
        let act = OutsideAct::Gesture(id.clone());
        card.update(cx, |card, cx| {
            card.hand_back(act, cx);
        });
    })
}

impl TitleCard {
    /// La rangée de gestes de ce titre, dans `room` points : le premier avec ses mots, les autres en ronds.
    fn outside_row(
        &self,
        face: &OutsideFace,
        id: &str,
        (room, over): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let me = cx.entity();
        let (leads, rounds): (Vec<_>, Vec<_>) = face.gestures.iter().partition(|gesture| gesture.leads);
        // Un seul geste garde ses mots : le premier ; un autre geste principal prend sa place de rond.
        let first = leads.first().map(|gesture| Lead {
            part: gesture.id.clone(),
            words: gesture.words.clone(),
            label: gesture.label.clone(),
            glyph: gesture.glyph,
            width: Lead::width_of(&gesture.words),
            click: click(&me, gesture),
        });
        let rounds = leads.iter().skip(1).copied().chain(rounds).map(|gesture| RoundAct {
            part: gesture.id.clone(),
            glyph: gesture.glyph,
            label: gesture.label.clone(),
            on: gesture.on,
            in_flight: gesture.busy,
            click: click(&me, gesture),
        });
        let more = self.outside_layer(|dress| &dress.more, size(px(36.0), px(36.0)), window, cx);
        lay(
            id,
            first.into_iter().collect(),
            rounds.collect(),
            (room, over),
            window,
            cx,
        )
        .children(more)
    }

    /// Ce que son volet porte.
    pub(in crate::cards) fn outside_flap(
        &self,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<FlapParts> {
        let face = self.outside.as_ref()?.face.clone();
        let id = format!("card.{}", self.model.key);
        let gestures = self.outside_row(&face, &id, (width - PAD * 2.0, self.playing(cx)), window, cx);
        let stars = face.stars.map(|value| {
            let p = theme::palette();
            let (hover, pick) = self.star_acts(cx);
            div()
                .relative()
                .flex_none()
                .child(stars_in(
                    (p.accent, p.text_tertiary),
                    &id,
                    16.0,
                    (value, self.star_hover),
                    hover,
                    pick,
                ))
                .child(self.control_zone(controls::STARS))
                .into_any_element()
        });
        Some(FlapParts {
            name: card_title(&self.model),
            facts: Some(face.facts),
            stars,
            chips: face.states,
            gestures: div()
                .relative()
                .child(gestures)
                .child(self.control_zone(controls::TRAY)),
        })
    }

    /// Au survol dans une grille : ses étoiles, puis son plateau.
    pub(in crate::cards) fn outside_hover(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<AnyElement>> {
        let face = self.outside.as_ref()?.face.clone();
        let id = format!("card.{}", self.model.key);
        let more = self.outside_layer(|dress| &dress.more, size(px(28.0), px(28.0)), window, cx);
        let trailer = self.offers_trailer(cx);
        let count = face.gestures.len() + usize::from(more.is_some()) + usize::from(trailer);
        if count == 0 && face.stars.is_none() {
            return Some(Vec::new());
        }
        let fit = tray_fit(f32::from(self.rest_width()), count);
        let s = Scale(fit.scale);
        let me = cx.entity();
        let white = theme::palette().on_media_primary;
        let buttons = face.gestures.iter().map(|gesture| {
            let tone = if gesture.leads {
                Tone {
                    rest: Some(on_media_accent()),
                    hover: on_media_accent(),
                    ink: on_accent_ink(),
                    hover_ink: on_accent_ink(),
                }
            } else {
                let ink = if gesture.on { on_media_accent() } else { white };
                Tone {
                    rest: None,
                    hover: theme::hex_alpha(0xFFFFFF, 0.32),
                    ink,
                    hover_ink: ink,
                }
            };
            let look = Look {
                glyph: gesture.glyph,
                tone,
                label: gesture.label.clone(),
            };
            let name = self.named(&format!(".{}", gesture.id));
            let button = tray_button(name, (s, TraySize::Sm), look, click(&me, gesture), window, cx);
            button.children(gesture.busy.then(|| in_flight_dot(s)))
        });
        let mut buttons: Vec<_> = buttons.collect();
        if trailer {
            let click = Self::click(&cx.entity(), TrayAction::Trailer);
            let id = self.named(".trailer");
            buttons.push(trailer_button(id, (s, TraySize::Sm), click, window, cx));
        }
        let mut group = Vec::new();
        if let Some(value) = face.stars.filter(|_| !self.still()) {
            let (hover, pick) = self.star_acts(cx);
            let stars = hover_stars(&id, s, 16.0, value, self.star_hover, hover, pick);
            let stars = stars.relative().child(self.control_zone(controls::STARS));
            group.push(yielding(stars.into_any_element(), self.playing(cx)));
        }
        if count > 0 {
            let tray = fit.lay(capsule(s, buttons).children(more)).relative();
            group.push(tray.child(self.control_zone(controls::TRAY)).into_any_element());
        }
        Some(group)
    }
}
