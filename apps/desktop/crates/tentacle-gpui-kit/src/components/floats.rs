//! LA COUCHE QUI FLOTTE (H-29) : tout ce qui est posé PAR-DESSUS le contenu — barre de sélection,
//! barre d'actions, bande accrochée, menu, feuille, avis, bulle — ARRÊTE le clic et le survol de ce
//! qu'il couvre : « je clique sur Tout marquer comme vu : si derrière le bouton il y a un truc à
//! sélectionner, il clique aussi sur le truc en arrière-plan » (Damien, 29/11).
//!
//! GPUI ne le fait pas seul : un élément peint par-dessus un autre laisse celui de dessous SURVOLÉ, et
//! les deux reçoivent le clic. `element.floats()` le pose une fois pour toutes sur la couche ; la
//! MOLETTE traverse (la page sous une barre défile toujours). Jamais sur un enfant d'une carte ou
//! d'une rangée (un bouton du plateau) : le survol de son parent tomberait.
use gpui::InteractiveElement;

/// La couche flottante arrête le clic et le survol de ce qu'elle couvre (la molette passe).
pub trait Floats: InteractiveElement + Sized {
    fn floats(self) -> Self {
        self.block_mouse_except_scroll()
    }
}

impl<E: InteractiveElement> Floats for E {}
