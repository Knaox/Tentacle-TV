//! LA CARTE HORS CHAMP — loin dans sa rangée, au-delà de l'écran d'une grille : personne ne la voit, mais chaque
//! image de l'interface la construisait en entier (une quarantaine d'éléments, des textes, des pastilles). À sa
//! place, une boîte de SA taille, relevée à son dernier dessin, qui tient son image en mémoire. Rien ne se voit :
//! la carte revient avant d'atteindre le bord.
use gpui::{AnyElement, App, Entity, Pixels, Size, canvas, div, prelude::*, size};

use super::card::TitleCard;
use crate::carry::carry;
use crate::images;
use crate::theme;

/// Ce qu'une carte occupe, et la largeur imposée qui l'a donnée.
pub(super) type Laid = std::rc::Rc<std::cell::Cell<Option<(Pixels, Size<Pixels>)>>>;

/// En deçà de cette distance de l'écran, une carte se dessine toujours.
pub const NEAR: f32 = 120.0;

impl TitleCard {
    /// Relève la taille de la carte dessinée (à poser dedans, elle est `relative()`).
    pub(super) fn laid_probe(&self) -> impl IntoElement + use<> {
        let (laid, width) = (self.laid.clone(), self.width);
        canvas(
            // Dans une grille, elle s'ouvre sans prendre plus de place.
            move |bounds, _, _| laid.set(Some((width, bounds.size))),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
    }

    /// Sa grille dit si elle la dessine, ou si elle n'y tient que sa place : une carte qui revient se construit en entier.
    pub fn set_standing(&mut self, stands: bool) {
        self.stands = stands;
    }

    pub fn is_standing(&self) -> bool {
        self.stands
    }

    /// Jamais dessinée (ou son contenu vient de changer).
    pub(crate) fn is_new(&self) -> bool {
        self.laid.get().is_none()
    }

    /// Son contenu ou sa rangée ont changé : sa place se relève à nouveau.
    pub(crate) fn forget_place(&self) {
        self.laid.set(None);
    }

    /// Rien ne s'y passe : ni survol, ni ouverture, ni aperçu, ni menu, ni halo de retour.
    fn at_rest(&self, cx: &App) -> bool {
        let still = !self.lift.is_running() && !self.reveal.is_running() && !self.open.is_running();
        still
            && !self.hovered
            && !self.card_hover
            && !self.mini_hover
            && !self.is_open()
            && self.mini.target() == 0.0
            && !self.mini.is_running()
            && !self.context_menu_open()
            && self.aside(cx) == Default::default()
            // `ring`, pas `halo` : lui rend quelque chose pour tout titre, et plus aucune carte n'était jamais au repos.
            && crate::comeback::ring(&self.model.item.id, theme::RADIUS_LG, cx).is_none()
    }

    /// La carte dans sa liste : au repos, portée par le défilement (`crate::carry`) ; dès qu'il s'y passe quelque
    /// chose, dessinée comme une autre.
    pub fn element(card: &Entity<Self>, cx: &App) -> AnyElement {
        let known = card
            .read(cx)
            .laid
            .get()
            .filter(|(width, _)| *width == card.read(cx).width);
        match known.filter(|_| card.read(cx).at_rest(cx)) {
            Some((_, whole)) => carry(card.clone().into(), whole).into_any_element(),
            None => card.clone().into_any_element(),
        }
    }

    /// Ce qui tient la place de la carte hors champ ; `None` : elle doit se dessiner (elle vit, ou sa taille à
    /// cette largeur n'est pas connue).
    pub fn away(&self, cx: &App) -> Option<AnyElement> {
        let (width, whole) = self.laid.get()?;
        if width != self.width || !self.at_rest(cx) {
            return None;
        }
        let landscape = self.landscape();
        let ratio = if landscape { 9.0 / 16.0 } else { 1.5 };
        let shown = size(self.width, self.width * ratio);
        let url = if landscape {
            &self.model.banner_url
        } else {
            &self.model.poster_url
        };
        let picture = url.clone().map(|url| images::hold(url, shown, None));
        let frame = self.model.resume_frame.as_ref().filter(|_| landscape && url.is_some());
        let frame = frame.map(|frame| {
            let tile = [frame.columns, frame.rows, frame.col, frame.row].map(|n| n as u32);
            images::hold(frame.url.clone(), shown, Some(tile))
        });
        let place = div().relative().flex_none().w(whole.width).h(whole.height);
        Some(place.children(picture).children(frame).into_any_element())
    }
}

/// Une carte de `from` à `to` est-elle hors champ, dans une vue de 0 à `view` ? PUR.
pub fn out_of_sight((from, to): (f32, f32), view: f32) -> bool {
    to < -NEAR || from > view + NEAR
}

/// Où commence et finit chaque carte d'une piste qui débute à `at` : `(place prise à gauche, largeur, place prise
/// à droite)`, un écart de `gap` entre deux. PUR.
pub fn along(at: f32, gap: f32, cards: impl IntoIterator<Item = (f32, f32, f32)>) -> Vec<(f32, f32)> {
    let mut at = at;
    let places = cards.into_iter().map(|(left, width, right)| {
        let from = at + left;
        let to = from + width;
        at = to + right + gap;
        (from, to)
    });
    places.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_drawn_before_it_reaches_the_edge() {
        // Des cartes de 168 tous les 182, dans une rangée de 1180 : la septième est au bord.
        let away = |index: usize, scrolled: f32| {
            let places = along(34.0 - scrolled, 14.0, (0..12).map(|_| (0.0, 168.0, 0.0)));
            out_of_sight(places[index], 1180.0)
        };
        assert!(!away(0, 0.0) && !away(6, 0.0));
        // La huitième, à 128 points du bord : pas encore ; un peu défilée, oui, avant de se voir.
        assert!(away(7, 0.0) && !away(7, 20.0));
        // Défilée : la première s'éloigne à gauche.
        assert!(!away(0, 300.0) && away(0, 340.0));
    }

    #[test]
    fn an_open_card_pushes_the_next_ones_back_in_sight() {
        // La première, ouverte de 307 ; la rangée défilée de 504 : la deuxième est à l'écran.
        let open = |index: usize| (0.0, if index == 0 { 475.0 } else { 168.0 }, 0.0);
        let places = along(34.0 - 504.0, 14.0, (0..3).map(open));
        assert_eq!(places[1], (19.0, 187.0));
        assert!(!out_of_sight(places[1], 1180.0));
    }
}
