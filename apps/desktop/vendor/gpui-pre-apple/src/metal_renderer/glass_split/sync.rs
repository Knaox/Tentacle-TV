//! TENTACLE (retouche n° 1) — D-29 : la page, les verres et leurs couches « dessus » changent dans
//! la MÊME image affichée.
//!
//! Les cadres des verres et des couches « dessus » (des vues d'AppKit) changent dans la transaction
//! Core Animation du fil principal ; une image Metal présentée par `presentDrawable` arrive par une
//! autre file, plus tard (la page : deux images de latence du `CAMetalDisplayLink`). Vu au banc, image
//! par image (vague 4E) : au clic sur un onglet de la barre, la couche « dessus » prend son nouveau
//! cadre UNE image avant sa nouvelle image — l'ancienne, étirée sur toute la bannière. Tant qu'un verre
//! vit, tout se présente donc DANS la transaction du tour de boucle, actions implicites coupées (une vue hôte
//! d'une couche glisserait sinon d'une image à l'autre). Et une image SANS verre de la même fenêtre aussi (`one_queue`) :
//! changer de file en route laisserait passer une page d'avant. `TENTACLE_GLASS_SYNC=off` : le chemin d'avant
//! (banc de comparaison).
use std::sync::OnceLock;

use objc2::msg_send;
use objc2::runtime::AnyClass;

/// La présentation synchronisée est-elle allumée (par défaut : oui) ?
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("TENTACLE_GLASS_SYNC").map_or(true, |v| v != "off"))
}

/// Coupe les actions implicites de la transaction COURANTE (implicite) du fil principal, celle qui
/// porte la pose des verres et les images présentées dans la transaction. Jamais de `begin`/`commit`
/// explicites ici : une validation explicite la plus extérieure lance le cycle d'affichage d'AppKit
/// (zones de suivi), qui rappelle GPUI pendant qu'il tient le verrou de sa fenêtre — interblocage vu
/// au banc. La transaction implicite est validée à la fin du tour de boucle, verrou rendu.
pub(crate) fn quiet_transaction() {
    if let Some(class) = AnyClass::get(c"CATransaction") {
        // SAFETY : méthode de classe publique de CATransaction, sur le fil principal.
        unsafe {
            let _: () = msg_send![class, setDisableActions: true];
        }
    }
}

/// I-3 (vague 4I) : `TENTACLE_GLASS_ORDER=old` pose les cadres AVANT de prendre les images (l'ordre
/// d'avant, banc de comparaison) ; par défaut, les images d'abord (`present`).
pub(crate) fn place_first() -> bool {
    static OLD: OnceLock<bool> = OnceLock::new();
    *OLD.get_or_init(|| std::env::var("TENTACLE_GLASS_ORDER").is_ok_and(|v| v == "old"))
}
