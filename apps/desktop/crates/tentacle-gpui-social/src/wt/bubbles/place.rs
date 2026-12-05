//! La PLACE de la pile des bulles, en règle pure : au-dessus de la bulle du chat (`MessageToastLayer`
//! du web : 64 points plus haut, même bord droit) ; panneau ouvert, À GAUCHE du panneau, ou au-dessus
//! s'il n'y a pas la place — jamais par-dessus le fil. Commandes du lecteur visibles, jamais plus bas
//! que leur bande (`CONTROLS_CLEAR`) ; jamais au-dessus de la barre du haut (`TOP_CLEAR`).

/// La bande des commandes du lecteur, en bas (frise et boutons) : la place d'origine du chat
/// (`bottom-40`), posée au-dessus d'elle.
pub const CONTROLS_CLEAR: f32 = 160.0;
/// La barre du haut du lecteur (titre, retour).
pub const TOP_CLEAR: f32 = 96.0;
/// La bulle du chat (48) et l'écart au-dessus d'elle.
const BUBBLE_CLEAR: f32 = 64.0;
const GAP: f32 = 12.0;
/// La place qu'il faut à gauche du panneau.
const STACK_W: f32 = 340.0;
const EDGE: f32 = 8.0;

/// Où se pose le chat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChatSpot {
    pub window_w: f32,
    pub window_h: f32,
    /// Le coin bas-droit de la bulle ou du panneau, compté du bord droit et du bas.
    pub right: f32,
    pub bottom: f32,
    /// Le panneau DESSINÉ (largeur, hauteur) ; `None` : la bulle, ou le chat effacé.
    pub panel: Option<(f32, f32)>,
    /// Les commandes du lecteur sont à l'écran.
    pub controls: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub right: f32,
    pub bottom: f32,
    /// La hauteur où la pile peut monter.
    pub budget: f32,
}

pub fn anchor(spot: ChatSpot) -> Anchor {
    let (right, bottom) = match spot.panel {
        Some((w, _)) if spot.window_w - (spot.right + w + GAP) >= STACK_W => (spot.right + w + GAP, spot.bottom),
        Some((_, h)) => (spot.right, spot.bottom + h + GAP),
        None => (spot.right, spot.bottom + BUBBLE_CLEAR),
    };
    let floor = if spot.controls { CONTROLS_CLEAR } else { EDGE * 2.0 };
    let right = right.clamp(EDGE, (spot.window_w - STACK_W).max(EDGE));
    let bottom = bottom.max(floor);
    Anchor {
        right,
        bottom,
        budget: (spot.window_h - bottom - TOP_CLEAR).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(panel: Option<(f32, f32)>) -> ChatSpot {
        ChatSpot {
            window_w: 1600.0,
            window_h: 900.0,
            right: 24.0,
            bottom: 160.0,
            panel,
            controls: true,
        }
    }

    #[test]
    fn au_dessus_de_la_bulle_du_chat() {
        assert_eq!(
            anchor(spot(None)),
            Anchor {
                right: 24.0,
                bottom: 224.0,
                budget: 900.0 - 224.0 - TOP_CLEAR
            }
        );
    }

    #[test]
    fn panneau_ouvert_a_sa_gauche_sinon_au_dessus() {
        assert_eq!(anchor(spot(Some((320.0, 420.0)))).right, 24.0 + 320.0 + 12.0);
        assert_eq!(anchor(spot(Some((320.0, 420.0)))).bottom, 160.0);
        // Panneau porté contre le bord gauche : plus de place à sa gauche, la pile passe au-dessus.
        let pushed = ChatSpot {
            right: 1250.0,
            ..spot(Some((320.0, 420.0)))
        };
        assert_eq!((anchor(pushed).right, anchor(pushed).bottom), (1250.0, 592.0));
    }

    #[test]
    fn jamais_sur_les_commandes_ni_hors_de_la_fenetre() {
        let low = ChatSpot {
            bottom: 0.0,
            right: -40.0,
            ..spot(Some((320.0, 420.0)))
        };
        let anchor_low = anchor(low);
        assert_eq!(anchor_low.bottom, CONTROLS_CLEAR);
        assert!(anchor_low.right >= 8.0);
        // Commandes retirées : la pile peut descendre.
        let free = ChatSpot {
            bottom: 0.0,
            controls: false,
            ..spot(None)
        };
        assert_eq!(anchor(free).bottom, 64.0);
        // Une fenêtre minuscule : aucun budget négatif.
        let tiny = ChatSpot {
            window_h: 200.0,
            ..spot(None)
        };
        assert_eq!(anchor(tiny).budget, 0.0);
    }
}
