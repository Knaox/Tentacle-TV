//! Ce que LA carte fait d'un titre hors bibliothèque : naître et se relire, dire son sujet, ses pastilles, sa
//! légende, rendre un geste à son hôte.
use gpui::{
    AnyElement, App, Context, Div, ElementId, Entity, IntoElement, Pixels, SharedString, Size, Window, div, prelude::*,
    px,
};
use tentacle_client::{CardModel, CardStatusKind};

use super::{Layer, Outside, OutsideAct, TitleRef};
use crate::cards::markers::ON_MEDIA_PILL;
use crate::cards::tray::slot;
use crate::cards::{CardShape, TitleCard};
use crate::theme;

impl TitleCard {
    /// La carte d'un titre hors bibliothèque, gardée sous `id` tant qu'elle est dessinée, et relue à chaque
    /// rendu de son hôte. `build` : ses réglages de naissance (`in_rail`…).
    pub fn outside(
        id: impl Into<ElementId>,
        (model, outside): (CardModel, Outside),
        shape: CardShape,
        build: impl FnOnce(TitleCard) -> TitleCard,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<TitleCard> {
        let (first, told) = (model.clone(), outside.clone());
        let card = window.use_keyed_state(id, cx, |_, cx| {
            let mut card = build(TitleCard::new(first, shape, cx));
            card.outside = Some(told);
            card
        });
        card.update(cx, |card, cx| {
            card.set_model(model, cx);
            card.set_outside(outside, cx);
        });
        card
    }

    /// Ce que l'hôte dit du titre, relu : une carte née d'un modèle (une grille mêlée) devient celle d'un titre hors
    /// bibliothèque ; rien ne se redessine si rien n'a changé.
    pub fn set_outside(&mut self, outside: Outside, cx: &mut Context<Self>) {
        let known = self.outside.as_ref().map(|outside| &outside.face);
        if known != Some(&outside.face) {
            self.forget_place();
            cx.notify();
        }
        self.outside = Some(outside);
    }

    /// Ma liste, J'aime : les marques du compte sur ce titre, à la place où une carte montre les siennes.
    pub fn set_statuses(&mut self, statuses: &[CardStatusKind], cx: &mut Context<Self>) {
        let mut states = [false; 3];
        for kind in statuses {
            states[slot(*kind)] = true;
        }
        if self.states != states {
            self.states = states;
            cx.notify();
        }
    }

    /// Le titre TMDB de cette carte, si c'est un titre hors bibliothèque.
    pub(in crate::cards) fn outside_title(&self) -> Option<TitleRef> {
        self.outside.as_ref()?.face.title
    }

    /// De quoi elle montre la bande-annonce (`preview::subject`) ; `None` : aucun aperçu.
    pub(in crate::cards) fn aims_at(&self) -> Option<String> {
        match &self.outside {
            Some(outside) => outside.face.title.map(|title| title.key()),
            None => crate::cards::preview::subject::of_card(&self.model),
        }
    }

    /// Son clic mène-t-il quelque part ? Un titre de la bibliothèque, toujours.
    pub(in crate::cards) fn leads_somewhere(&self) -> bool {
        self.outside.as_ref().is_none_or(|outside| outside.face.opens)
    }

    /// Rend un geste à l'hôte, après ce tour : il redessine souvent la carte qui le lui rend.
    pub(in crate::cards) fn hand_back(&self, act: OutsideAct, cx: &mut Context<Self>) -> bool {
        let Some(outside) = &self.outside else {
            return false;
        };
        let hand = outside.hand.clone();
        cx.defer(move |cx| hand(act, cx));
        true
    }

    /// Ce que l'hôte pose au pied de l'image.
    pub(in crate::cards) fn outside_foot(&self) -> f32 {
        self.outside.as_ref().map_or(0.0, |outside| outside.face.foot)
    }

    /// Un calque de l'hôte, s'il en a un.
    pub(in crate::cards) fn outside_layer(
        &self,
        which: impl Fn(&super::Dress) -> &Option<Layer>,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let layer = which(&self.outside.as_ref()?.dress).clone()?;
        layer(size, window, cx)
    }

    /// Ce qui se pose sur l'image d'un titre hors bibliothèque, au repos comme ouverte : l'habillage de l'hôte,
    /// puis ses pastilles.
    pub(in crate::cards) fn dressed(&self, size: Size<Pixels>, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let over = self.outside_layer(|dress| &dress.over, size, window, cx);
        let badges = self.outside_badges(f32::from(size.width));
        over.into_iter().chain(badges).collect()
    }

    /// Ses pastilles, en haut à gauche de l'image : les mots de l'extension, jamais coupés en capitales.
    fn outside_badges(&self, width: f32) -> Option<AnyElement> {
        let badges = &self.outside.as_ref()?.face.badges;
        if badges.is_empty() {
            return None;
        }
        let pills = badges.iter().map(|badge| {
            div()
                .flex()
                .flex_none()
                .max_w_full()
                .items_center()
                .h(px(22.0))
                .px(px(8.0))
                .rounded(px(7.0))
                .bg(ON_MEDIA_PILL)
                .text_size(px(12.0))
                .line_height(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(badge.ink)
                .child(div().min_w_0().truncate().child(badge.label.clone()))
        });
        let marks = self.states.iter().filter(|on| **on).count();
        let longest = badges.iter().map(|badge| badge.label.chars().count()).max();
        let row = div()
            .absolute()
            .left(px(8.0))
            .top(px(badge_top(width, marks, longest.unwrap_or_default())))
            .right(px(8.0))
            .flex()
            .flex_wrap()
            .gap(px(4.0));
        Some(row.children(pills).into_any_element())
    }

    /// Ses lignes de légende.
    pub(in crate::cards) fn outside_caption(&self) -> Option<Vec<String>> {
        Some(self.outside.as_ref()?.face.caption.clone())
    }

    /// La légende d'un titre hors bibliothèque : ses lignes l'une sous l'autre, et ce que l'hôte pose dessous.
    pub(in crate::cards) fn stacked(lines: Vec<String>, under: Option<AnyElement>) -> Div {
        let p = theme::palette();
        div()
            .text_size(px(13.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary)
            .children(lines.into_iter().map(|line| div().truncate().child(line)))
            .children(under)
    }

    /// Le nom de la carte dans l'arbre, pour ses calques.
    pub(in crate::cards) fn named(&self, part: &str) -> SharedString {
        SharedString::from(format!("card.{}{part}", self.model.key))
    }
}

/// À quelle hauteur poser les pastilles : la première ligne, ou la suivante quand une petite affiche ne tient pas la plus
/// longue (`letters`) à côté des marques du compte, en haut à droite. PUR.
fn badge_top(width: f32, marks: usize, letters: usize) -> f32 {
    const EDGE: f32 = 8.0;
    const ROUND: f32 = 24.0;
    const GAP: f32 = 4.0;
    let pill = 16.0 + letters as f32 * 6.8;
    let taken = marks as f32 * (ROUND + GAP);
    if marks == 0 || EDGE * 2.0 + pill + taken <= width {
        EDGE
    } else {
        EDGE + ROUND + GAP
    }
}

#[cfg(test)]
mod tests {
    use super::badge_top;

    #[test]
    fn a_long_badge_leaves_the_marks_their_corner() {
        let long = "En cours · 52 %".chars().count();
        // Une affiche de grille : à côté d'un signet et d'un cœur, il n'y a pas la place.
        assert_eq!(badge_top(149.0, 2, long), 36.0);
        assert_eq!(badge_top(149.0, 0, long), 8.0);
        assert_eq!(badge_top(149.0, 1, "Demandé".chars().count()), 8.0);
        assert_eq!(badge_top(300.0, 2, long), 8.0);
    }
}
