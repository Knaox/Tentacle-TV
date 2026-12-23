//! Le GLISSER-DÉPOSER du tableau (`TicketCard draggable`, `TicketColumn onDrop`), administration
//! seulement, hors sélection : la carte saisie suit le pointeur (l'image de glisser du navigateur :
//! la carte elle-même, à demi transparente), la carte d'origine s'estompe (`opacity-50`), la colonne
//! survolée se teinte (`bg-surface-2`, filet d'accent de 1,5 à l'intérieur), le lâcher déplace le
//! ticket (optimiste : `useUpdateTicketStatus`).
use gpui::{Context, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, px};
use tentacle_client::TicketCard;

/// Ce qui voyage avec le pointeur : le ticket, sa colonne de départ, et de quoi dessiner sa carte.
#[derive(Clone)]
pub struct DraggedTicket {
    pub id: String,
    pub from: String,
    pub card: TicketCard,
    pub all: bool,
    pub width: Pixels,
}

/// L'image de glisser : la carte, à la largeur de sa colonne, comme le navigateur la photographie.
pub struct Ghost(pub DraggedTicket);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dragged = &self.0;
        div()
            .w(dragged.width)
            .opacity(0.85)
            .child(super::board::card_face(&dragged.card, dragged.all, false, false))
    }
}

/// La largeur d'une carte : la page (fenêtre moins le rail, ses marges, celles de l'écran) en
/// quatre colonnes de 12 d'écart, moins leur marge intérieure.
pub fn card_width(window: &Window, inset: Pixels) -> Pixels {
    let page = tentacle_gpui_kit::page::width(window) - inset;
    ((page - px(36.0)) / 4.0 - px(24.0)).max(px(160.0))
}
