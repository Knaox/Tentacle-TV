//! La carte de bibliothèque qui s'ouvre : si elle le peut, quand elle le demande, de combien elle est ouverte.
use gpui::{Context, Entity, Pixels, Window, div, prelude::*, px};

use super::flap::{FlapParts, PAD};
use super::gestures::{About, row};
use super::{OPENING, geometry, setting, turn};
use crate::cards::shared::{self, OverlaySurface, rating_identity};
use crate::cards::stars::stars_in;
use crate::cards::tray::TrayAction;
use crate::cards::{CardShape, TitleCard, card_title};
use crate::theme;

impl TitleCard {
    /// Dans une grille dont la ligne peut se dérouler.
    pub(crate) fn in_grid(&self) -> bool {
        self.seat().is_some_and(|seat| seat.holds())
    }

    /// Peut-elle s'ouvrir ? Une affiche, dans une rangée ou une grille : d'elle-même quand le réglage est allumé,
    /// à la demande dans une page qu'on parcourt (`still`).
    pub(crate) fn opens(&self, cx: &gpui::App) -> bool {
        let here = (self.in_rail || self.in_grid()) && self.shape == CardShape::Poster;
        let wanted = if self.still() {
            self.asked || self.is_open() || self.open.is_running()
        } else {
            setting::enabled(cx)
        };
        here && wanted
    }

    /// Le pointeur est entré ou sorti, ou quelque chose l'interdit maintenant (Échap, une fenêtre, un
    /// menu) : la carte le dit à `turn`, une fois par changement.
    pub(crate) fn sync_open(&mut self, cx: &mut Context<Self>) {
        // Mille cartes l'entendent quand la page se met à défiler : seules la survolée et l'ouverte ont à répondre.
        if !self.hovered && !self.wants_open {
            return;
        }
        let leaving = crate::route::current(cx).path != self.born_path;
        let covered = crate::components::modal::is_open(cx);
        let present = crate::front::present(cx);
        // La page a glissé sous une main immobile : elle ne vise personne, même si elle allait s'ouvrir.
        let aims = self.is_open() || self.asked || crate::cards::preview::gates::gates(cx).read(cx).hand_moved();
        let wants = present && aims && self.hovered && self.opens(cx) && !leaving && !covered && !self.dismissed;
        if wants == self.wants_open {
            return;
        }
        self.wants_open = wants;
        let (card, id) = (cx.entity(), cx.entity_id());
        let turn = turn::turn(cx);
        // Après ce tour : `turn` rappelle la carte, qui est en train de changer.
        cx.defer(move |cx| {
            turn.update(cx, |turn, cx| {
                if wants {
                    turn.enter(&card, cx);
                } else {
                    turn.leave(id, cx);
                }
            });
        });
    }

    /// `turn` l'ouvre ou la referme.
    pub(super) fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        let target = if open { 1.0 } else { 0.0 };
        if self.open.target() == target {
            return;
        }
        let length = if crate::device::reduced_motion() {
            std::time::Duration::ZERO
        } else {
            OPENING
        };
        self.open.go(target, length, theme::ease_out());
        if !open {
            self.forget_trailer();
        }
        cx.notify();
    }

    /// Ce que son volet porte : son titre, ses étoiles, ses puces, ses gestes, dans `width` points.
    pub(crate) fn flap_parts(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> FlapParts {
        let missing = self.trailer_missing(cx);
        if let Some(mut parts) = self.outside_flap(width, window, cx) {
            parts.chips.splice(0..0, missing);
            return parts;
        }
        let identity = rating_identity(&self.model);
        let rateable = identity.is_some() && shared::feature_available(cx, "library.personalRating");
        let surface = if self.reco {
            OverlaySurface::Reco
        } else {
            OverlaySurface::Preview
        };
        let shared = self.shared.read(cx);
        let overlay = shared.overlay(surface, self.resumes(), rateable).cloned();
        let device = shared.device_state(&self.model.item.id);
        let value = identity.as_ref().and_then(|identity| shared.rating_of(identity));
        let (id, name, entity) = (format!("card.{}", self.model.key), card_title(&self.model), cx.entity());
        let about = About {
            name: &name,
            episode: self.model.item.r#type == "Episode",
            states: self.states,
            device,
        };
        let gestures = overlay.as_ref().map(|overlay| {
            let on = |action| match action {
                // Le clic de la carte ouvre déjà la fiche ; la place va aux autres.
                TrayAction::Request | TrayAction::Details | TrayAction::Trailer => None,
                _ => Some(Self::click(&entity, action)),
            };
            row(
                &id,
                (overlay, about),
                (width - PAD * 2.0, self.playing(cx)),
                on,
                window,
                cx,
            )
        });
        let stars = overlay.as_ref().filter(|overlay| overlay.rate).map(|_| {
            let p = theme::palette();
            let inks = (p.accent, p.text_tertiary);
            let (hover, pick) = self.star_acts(cx);
            div()
                .relative()
                .flex_none()
                .child(stars_in(inks, &id, 16.0, (value, self.star_hover), hover, pick))
                .child(self.control_zone(0))
                .into_any_element()
        });
        let meta = self.meta.as_ref();
        let quality = meta
            .into_iter()
            .flat_map(|meta| &meta.quality)
            .map(|chip| chip.text.clone());
        let languages = meta
            .and_then(|meta| meta.languages.as_ref())
            .map(|pill| pill.text.clone());
        FlapParts {
            name,
            facts: None,
            stars,
            chips: missing.into_iter().chain(quality).chain(languages).collect(),
            gestures: div()
                .relative()
                .flex_none()
                .children(gestures)
                .child(self.control_zone(1)),
        }
    }

    /// Ouverte, ou en train de s'ouvrir : sa rangée la montre entière.
    pub fn is_open(&self) -> bool {
        self.open.target() >= 1.0
    }

    /// La largeur que sa rangée lui donne.
    pub(crate) fn rest_width(&self) -> Pixels {
        self.width
    }

    /// La largeur qu'elle a, ouverte.
    pub fn open_width(&self) -> Pixels {
        if let Some(seat) = self.seat().filter(|_| !self.in_rail) {
            return px(seat.open_width(f32::from(self.width)));
        }
        let height = f32::from(self.width) * 1.5;
        px(geometry::open_width(self.window_width, height))
    }

    /// Ce que l'ouverture ajoute à sa largeur, à cet instant.
    pub fn opened(&self) -> Pixels {
        (self.open_width() - self.width) * self.open.value(theme::ease_out())
    }
}

/// La carte ouverte d'une rangée, s'il y en a une : son rang.
pub fn open_index(cards: &[Entity<TitleCard>], cx: &gpui::App) -> Option<usize> {
    cards.iter().position(|card| card.read(cx).is_open())
}
