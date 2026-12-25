//! La PLACE de chaque carte sur la piste d'une rangée.
use gpui::{Context, Window, div, prelude::*, px};

use super::{GUTTER_LEFT, Rail, entrance, jostle};
use crate::cards::sizes::ROW_GAP;
use crate::cards::{TitleCard, away};
use crate::motion::mover::mover;
use crate::near;

impl Rail {
    /// Les cartes de la piste. Une affiche ouverte prend sa place d'elle-même ; « Ouvrir la carte » coupé, elles
    /// s'écartent pour l'aperçu qui flotte sur l'une d'elles : celles d'avant reculent, celles d'après avancent.
    /// Hors champ, une carte laisse sa place (`cards::away`) ; `view` : la largeur de la page.
    pub(super) fn spaced_cards(&self, view: f32, window: &mut Window, cx: &Context<Self>) -> Vec<gpui::AnyElement> {
        let rooms: Vec<(f32, f32)> = self.cards.iter().map(|card| card.read(cx).room(cx)).collect();
        let before: f32 = rooms.iter().map(|(left, _)| left).sum();
        let start = f32::from(GUTTER_LEFT + self.scroll.offset().x) - before;
        let widths = self.cards.iter().zip(&rooms).map(|(card, (left, right))| {
            let card = card.read(cx);
            (*left, f32::from(card.rest_width() + card.opened()), *right)
        });
        let places = away::along(start, ROW_GAP, widths);
        // L'entrée de la rangée se joue sur de vraies cartes.
        let settled = self.entrance.settled();
        self.cards
            .iter()
            .zip(rooms)
            .enumerate()
            .map(|(index, (card, (left, right)))| {
                // Tout recule de la place prise à gauche ; la carte la reprend à sa gauche.
                let lead = if index == 0 { -before } else { 0.0 };
                let spare = settled && away::out_of_sight(places[index], view);
                if let Some(place) = spare.then(|| card.read(cx).away(cx)).flatten() {
                    return place;
                }
                // Retenue, la rangée ne se voit pas : ses cartes neuves se construisent en quelques images, pas toutes
                // dans la même, au milieu d'un défilement. La première, toujours : elle lui donne sa hauteur.
                let unseen = index > 0 && self.entrance.held() && card.read(cx).is_new();
                if unseen && !near::take_turn(window) {
                    return div().flex_none().w(card.read(cx).rest_width()).into_any_element();
                }
                let element = if lead == 0.0 && left == 0.0 && right == 0.0 {
                    TitleCard::element(card, cx)
                } else {
                    div()
                        .flex()
                        .flex_none()
                        .ml(px(lead + left))
                        .mr(px(right))
                        .child(card.clone())
                        .into_any_element()
                };
                let element = mover(jostle::key(card.entity_id()), element).into_any_element();
                entrance::card(self.entrance, index, element)
            })
            .collect()
    }
}
