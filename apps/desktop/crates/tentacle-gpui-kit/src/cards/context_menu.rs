//! Le MENU DU CLIC DROIT d'une carte (`MediaContextMenu.tsx`, `useCardContextMenu.ts`) : un second
//! chemin vers les bascules du survol — Ma liste, favori, vu —, dans le MÊME ordre, avec les mêmes
//! glyphes et les mêmes libellés (`cardActionEntries` : le libellé dit ce que fera le geste). La
//! lecture et la note restent au survol : le menu n'est qu'un raccourci. Un titre hors bibliothèque y a
//! tous ses gestes, « Demander » en tête.
//!
//! Posé au point du clic (`FloatingLayer side="bottom" align="start" gap={2}`, 240 de large au
//! moins), gardé dans la fenêtre ; Échap, un appui ailleurs ou un défilement le referment. Un menu
//! ouvert couvre la page : l'aperçu de la carte s'arrête.
use gpui::{
    Anchor, AnyElement, App, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    Pixels, Point, ScrollEvent, Styled, Subscription, Window, div, point, px,
};
use tentacle_client::{CARD_STATUS_ORDER, CardStatusKind};

use super::card::TitleCard;
use super::outside::{OutsideAct, OutsideGesture};
use super::tray::{slot, toggle_glyph, toggle_label_key};
use crate::components::{MenuItem, floating, menu};
use crate::{i18n, theme};

/// L'écart entre le point du clic et le menu (`gap={2}`).
const GAP: f32 = 2.0;

/// Le menu ouvert : où, et l'écoute d'Échap qui le tient.
pub(super) struct ContextMenu {
    at: Point<Pixels>,
    _escape: Subscription,
}

/// Les entrées du menu : les bascules du survol de la carte, dans son ordre (toutes les trois
/// tant que le moteur n'a pas répondu — une carte de la bibliothèque les a toujours).
pub(super) fn menu_kinds(toggles: Option<Vec<CardStatusKind>>) -> Vec<CardStatusKind> {
    toggles.unwrap_or_else(|| CARD_STATUS_ORDER.to_vec())
}

impl TitleCard {
    /// Le clic droit : le menu s'ouvre au point du clic (un second clic droit le déplace).
    pub(super) fn open_context_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        // Un titre hors bibliothèque dont l'hôte ne sait rien faire : pas de menu vide.
        if self
            .outside
            .as_ref()
            .is_some_and(|outside| outside.face.gestures.is_empty())
        {
            return;
        }
        let card = cx.entity().downgrade();
        let escape = App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" {
                crate::comeback::escape_spent();
                let _ = card.update(cx, |card, cx| card.close_context_menu(cx));
            }
        });
        self.context_menu = Some(ContextMenu { at, _escape: escape });
        self.sync_engine(cx);
        cx.notify();
    }

    pub(super) fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu.take().is_some() {
            self.settle_hover(cx);
            self.sync_engine(cx);
            cx.notify();
        }
    }

    /// Le menu déborde de la carte et de sa rangée : tant qu'il est ouvert, la main y est encore chez elle.
    pub fn context_menu_open(&self) -> bool {
        self.context_menu.is_some()
    }

    /// Le menu, s'il est ouvert.
    pub(super) fn context_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.context_menu.as_ref()?.at;
        let rows = match &self.outside {
            Some(outside) => Self::outside_rows(&outside.face.gestures, cx),
            None => self.library_rows(cx),
        };
        let close = cx.listener(|card: &mut TitleCard, event: &MouseDownEvent, _: &mut Window, cx| {
            // Un clic droit sur la carte elle-même DÉPLACE le menu (son propre geste s'en charge).
            let on_card = card.anchor.get().is_some_and(|bounds| bounds.contains(&event.position));
            if !(event.button == MouseButton::Right && on_card) {
                card.close_context_menu(cx);
            }
        });
        let scrolled = cx.listener(|card: &mut TitleCard, _: &ScrollEvent, _: &mut Window, cx| {
            card.close_context_menu(cx);
        });
        let panel = div().on_scroll(scrolled).child(menu().min_w(px(240.0)).children(rows));
        Some(floating("card-menu", Anchor::TopLeft, at + point(px(0.0), px(GAP)), panel, close).into_any_element())
    }

    /// Les gestes d'un titre hors bibliothèque : ceux de sa carte, dans l'ordre et les mots de son hôte.
    fn outside_rows(gestures: &[OutsideGesture], cx: &mut Context<Self>) -> Vec<MenuItem> {
        let p = theme::palette();
        let entity = cx.entity();
        let row = |gesture: &OutsideGesture| {
            let (entity, id) = (entity.clone(), gesture.id.clone());
            let words = if gesture.words.is_empty() {
                &gesture.label
            } else {
                &gesture.words
            };
            MenuItem::new(
                gpui::SharedString::from(format!("card-menu.{}", gesture.id)),
                words.clone(),
            )
            .icon(gesture.glyph)
            .icon_ink(if gesture.on || gesture.leads {
                p.accent
            } else {
                p.text_tertiary
            })
            .strong(gesture.on)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                entity.update(cx, |card, cx| {
                    card.close_context_menu(cx);
                    card.hand_back(OutsideAct::Gesture(id.clone()), cx);
                });
            })
        };
        gestures.iter().map(row).collect()
    }

    /// Les bascules d'un titre de la bibliothèque.
    fn library_rows(&self, cx: &mut Context<Self>) -> Vec<MenuItem> {
        let p = theme::palette();
        let entity = cx.entity();
        let kinds = menu_kinds(self.overlay(cx).map(|overlay| overlay.toggles));
        let row = |kind: CardStatusKind| {
            let active = self.states[slot(kind)];
            let entity = entity.clone();
            MenuItem::new(
                gpui::SharedString::from(format!("card-menu.{}", kind.as_str())),
                i18n::tr(toggle_label_key(kind, active)),
            )
            .icon(toggle_glyph(kind, active))
            .icon_ink(if active { p.accent } else { p.text_tertiary })
            .strong(active)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                entity.update(cx, |card, cx| {
                    card.close_context_menu(cx);
                    card.toggle(kind, cx);
                });
            })
        };
        kinds.into_iter().map(row).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_menu_reprend_les_bascules_du_survol_dans_leur_ordre() {
        assert_eq!(menu_kinds(None), CARD_STATUS_ORDER.to_vec());
        let told = vec![CardStatusKind::Favorite, CardStatusKind::Watched];
        assert_eq!(menu_kinds(Some(told.clone())), told);
    }

    #[test]
    fn le_libelle_dit_ce_que_fera_le_geste() {
        assert_eq!(
            toggle_label_key(CardStatusKind::Watchlist, false),
            "cards:addToWatchlist"
        );
        assert_eq!(
            toggle_label_key(CardStatusKind::Watchlist, true),
            "cards:removeFromWatchlist"
        );
        assert_eq!(toggle_label_key(CardStatusKind::Watched, true), "cards:markUnwatched");
    }
}
