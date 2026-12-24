//! Le POINTEUR sur la carte : son survol (la carte OU sa mini-carte), ses mouvements et la
//! molette, que la machine de l'aperçu apprend.
use gpui::{Context, Div, HoverListenerMode, MouseMoveEvent, Pixels, Point, ScrollEvent, Stateful, prelude::*};

use super::card::TitleCard;
use super::preview::drive::Msg;

/// Le pointeur est-il VRAIMENT dans la fenêtre ? Linux : GPUI relit sa place chez le client Wayland
/// quand la fenêtre change de taille — une place commune à toutes les fenêtres de l'app, et (0, 0)
/// hors d'elles. Le pointeur parti sur le PiP (ou hors de l'app), la page revenue tenait pour
/// survolé ce qui est en haut à gauche : la première carte lançait son aperçu sous un pointeur
/// absent. macOS et Windows lisent la vraie place du pointeur : rien n'y change.
pub(crate) fn pointer_in_window(window: &gpui::Window) -> bool {
    !cfg!(target_os = "linux") || window.is_window_hovered()
}

/// Un mouvement SUR la case (bouton relâché, sans glisser) alors qu'elle se croit quittée : le
/// survol écarté par `pointer_in_window` revient — GPUI la tenait déjà pour survolée et ne le
/// redira pas. Linux seulement : ailleurs, rien n'est écarté.
pub(crate) fn hover_returns(event: &MouseMoveEvent, hovered: bool, window: &gpui::Window, cx: &gpui::App) -> bool {
    cfg!(target_os = "linux")
        && !hovered
        && event.pressed_button.is_none()
        && !cx.has_active_drag()
        && window.is_window_hovered()
}

impl TitleCard {
    /// Le pointeur entre sur la carte ou sur sa mini-carte, ou en sort : la carte est survolée
    /// tant qu'il est sur l'une des deux. Les deux avis d'un même mouvement se lisent ensemble.
    pub(super) fn hover_changed(
        &mut self,
        on_mini: bool,
        hovered: bool,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let hovered = hovered && pointer_in_window(window);
        if on_mini {
            self.mini_hover = hovered;
        } else {
            self.card_hover = hovered;
        }
        super::preview::trace::line(&self.model.key, || {
            format!("pointeur : {} {hovered}", if on_mini { "mini-carte" } else { "carte" })
        });
        // Le pointeur est-il encore dans le cadre de la carte ? (Une mini-carte qui s'en va le
        // rend à la carte : ce n'est pas une sortie, la garde d'une fermeture tient.)
        let position = window.mouse_position();
        self.pointer_inside = self.anchor.get().is_some_and(|bounds| bounds.contains(&position));
        self.locate_pointer(position, cx);
        let entity = cx.entity();
        cx.defer(move |cx| {
            entity.update(cx, |card, cx| card.settle_hover(cx));
        });
    }

    /// Survolée tant que la souris est sur elle, sur sa bande-annonce, ou dans son menu ouvert.
    pub(super) fn settle_hover(&mut self, cx: &mut Context<Self>) {
        let hovered = self.card_hover || self.mini_hover || (self.hovered && self.context_menu_open());
        self.set_hovered(hovered, cx);
    }

    /// La mini-carte n'est plus dessinée (bande-annonce finie, fermée, échouée) alors qu'elle tenait
    /// le survol. GPUI ne dit rien d'un élément qui n'est plus peint (son `on_hover` ne se joue
    /// qu'à un mouvement ou à SA peinture) : sans ceci, la carte restait survolée pour toujours —
    /// plus de sortie, plus d'aperçu. Le survol revient à la carte d'après la VRAIE place du
    /// pointeur : resté dessus, rien ne bouge (la machine ne repart pas, comme dans la référence
    /// où la mini-carte est une enfant de la carte) ; ailleurs, la carte est quittée.
    pub(super) fn mini_gone(&mut self, window: &gpui::Window, cx: &mut Context<Self>) {
        if !self.mini_hover {
            return;
        }
        self.mini_hover = false;
        let position = window.mouse_position();
        self.card_hover = self.anchor.get().is_some_and(|bounds| bounds.contains(&position));
        self.pointer_inside = self.card_hover;
        super::preview::trace::line(&self.model.key, || {
            format!(
                "mini-carte retirée sous le pointeur : survol rendu à la carte ({})",
                self.card_hover
            )
        });
        let entity = cx.entity();
        cx.defer(move |cx| {
            entity.update(cx, |card, cx| card.settle_hover(cx));
        });
    }

    /// Le pointeur a bougé sur la carte : au-delà du seuil, la machine de l'aperçu l'apprend (un
    /// pointeur qui bouge n'a pas encore choisi cette carte).
    pub(super) fn pointer_moved(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        // Un vrai mouvement rouvre la porte du silence ; la place du pointeur décide de l'aperçu.
        super::preview::gates::gates(cx).update(cx, |gates, cx| gates.pointer_moved(position, cx));
        self.locate_pointer(position, cx);
        self.stir(cx);
        let Some(drive) = &self.preview else {
            return;
        };
        let threshold = self
            .shared
            .read(cx)
            .preview_settings()
            .map_or(6.0, |settings| settings.timing.intent_move_px as f32);
        let moved = self.pointer.is_none_or(|last| {
            let (dx, dy) = (f32::from(position.x - last.x), f32::from(position.y - last.y));
            dx.hypot(dy) > threshold
        });
        if moved {
            self.pointer = Some(position);
            drive.send(Msg::Move);
        }
    }

    /// La molette a tourné sur la carte (ou sur sa mini-carte, qu'elle traverse) : la page défile,
    /// la porte du silence se ferme (`preview::gates`).
    pub(super) fn wheel_turned(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        super::preview::gates::gates(cx).update(cx, |gates, cx| gates.wheel(position, cx));
        if let Some(drive) = &self.preview {
            drive.send(Msg::Move);
        }
    }

    /// Les écouteurs du pointeur de la mini-carte : son survol, ses mouvements, la molette — le
    /// survol tient malgré une touche (`InputModalityIndependent` : GPUI le retirait au clavier,
    /// la référence jamais).
    pub(super) fn mini_pointer(element: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        element
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|card, hovered: &bool, window, cx| card.hover_changed(true, *hovered, window, cx)))
            .on_mouse_move(cx.listener(|card, event: &MouseMoveEvent, _, cx| {
                let position = event.position;
                card.stir(cx);
                super::preview::gates::gates(cx).update(cx, |gates, cx| gates.pointer_moved(position, cx));
            }))
            .on_scroll(cx.listener(|card, event: &ScrollEvent, _, cx| card.wheel_turned(event.position, cx)))
    }
}
