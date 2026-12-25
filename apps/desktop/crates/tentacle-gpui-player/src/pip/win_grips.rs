//! Les BORDS de la fenêtre PiP sous Windows (règles pures) : une fenêtre sans bordure n'en a
//! aucun ; la sous-classe répond à `WM_NCHITTEST` d'après ces règles (`windows_hooks.rs`). La
//! bande longe le bord À L'INTÉRIEUR de l'image (la fenêtre n'a pas de marge d'ombre comme sous
//! macOS ou Linux) et s'arrête avant les boutons (posés à 8 DIP du bord) ; sur une bande, près
//! d'un coin libre, c'est le coin — une prise de 28 DIP, comme la poignée de macOS et de Linux.
//! Ancrée (dans son coin en bas à droite de l'application), seuls les deux bords d'en face et leur
//! coin se tirent ; flottante, les quatre.

use super::resize::{Grip, Grips};
use crate::contract::PipMode;

/// La bande saisissable le long d'un bord, en DIP (les boutons commencent juste après).
pub const EDGE_BAND_DIP: f64 = 8.0;
/// La portée d'un coin le long de la bande, en DIP (`CORNER_REACH` de la poignée des autres
/// systèmes).
pub const CORNER_REACH_DIP: f64 = 28.0;

/// Les bords libres du mode : ancrée, son coin en bas à droite reste tenu.
pub fn grips_of(mode: PipMode) -> Grips {
    match mode {
        PipMode::Docked => Grips::facing(true, true),
        PipMode::Floating => Grips {
            left: true,
            right: true,
            top: true,
            bottom: true,
        },
    }
}

/// Un clic sur la fenêtre l'active-t-il ? Ancrée, non : elle fait partie de la page. Active, elle rendait celle de
/// l'application INACTIVE — GPUI la bride alors à 30 images par seconde, toute l'app traînait jusqu'au clic suivant, et
/// ses raccourcis ne répondaient plus. Flottante au-dessus d'une autre app, oui : Espace et I sont pour elle.
pub fn takes_focus(mode: PipMode) -> bool {
    mode == PipMode::Floating
}

/// Le bord sous `point` (pixels, repère de la fenêtre de taille `window`), à l'échelle `scale`
/// (DPI / 96).
pub fn grip_under(grips: Grips, point: (f64, f64), window: (f64, f64), scale: f64) -> Option<Grip> {
    let k = if scale > 0.0 { scale } else { 1.0 };
    grips.at(point, window, EDGE_BAND_DIP * k, CORNER_REACH_DIP * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: (f64, f64) = (480.0, 270.0);

    #[test]
    fn a_click_on_the_docked_window_leaves_the_app_active() {
        assert!(!takes_focus(PipMode::Docked));
        assert!(takes_focus(PipMode::Floating));
    }

    #[test]
    fn a_floating_window_offers_four_edges_and_wide_corners() {
        let all = grips_of(PipMode::Floating);
        let at = |x, y| grip_under(all, (x, y), WINDOW, 1.0);
        assert_eq!(at(3.0, 135.0), Some(Grip::Left));
        assert_eq!(at(476.0, 135.0), Some(Grip::Right));
        assert_eq!(at(240.0, 2.0), Some(Grip::Top));
        assert_eq!(at(240.0, 266.0), Some(Grip::Bottom));
        // Les coins : une prise de 28 DIP le long de chaque bande (6 × 6 avant).
        assert_eq!(at(25.0, 4.0), Some(Grip::TopLeft));
        assert_eq!(at(4.0, 25.0), Some(Grip::TopLeft));
        assert_eq!(at(460.0, 266.0), Some(Grip::BottomRight));
        assert_eq!(at(476.0, 250.0), Some(Grip::BottomRight));
        assert_eq!(at(476.0, 5.0), Some(Grip::TopRight));
        assert_eq!(at(5.0, 266.0), Some(Grip::BottomLeft));
    }

    #[test]
    fn the_band_stops_before_the_buttons() {
        let all = grips_of(PipMode::Floating);
        // Les boutons du haut sont à 8 DIP des bords : leur coin n'est plus une prise.
        assert_eq!(grip_under(all, (8.0, 8.0), WINDOW, 1.0), None);
        assert_eq!(grip_under(all, (240.0, 135.0), WINDOW, 1.0), None);
        assert_eq!(grip_under(all, (7.9, 135.0), WINDOW, 1.0), Some(Grip::Left));
    }

    #[test]
    fn a_docked_window_offers_only_the_edges_facing_its_corner() {
        let docked = grips_of(PipMode::Docked);
        let at = |x, y| grip_under(docked, (x, y), WINDOW, 1.0);
        assert_eq!(at(3.0, 135.0), Some(Grip::Left));
        assert_eq!(at(240.0, 3.0), Some(Grip::Top));
        assert_eq!(at(20.0, 3.0), Some(Grip::TopLeft));
        // Le coin tenu, en bas à droite : rien ne s'y tire.
        assert_eq!(at(476.0, 135.0), None);
        assert_eq!(at(240.0, 266.0), None);
        assert_eq!(at(476.0, 266.0), None);
        // Le bord gauche près du bas reste le bord gauche (le coin d'en bas est tenu).
        assert_eq!(at(3.0, 260.0), Some(Grip::Left));
    }

    #[test]
    fn the_grips_follow_the_screen_scale() {
        let all = grips_of(PipMode::Floating);
        let window = (960.0, 540.0);
        // À 200 % : la bande fait 16 pixels, la portée d'un coin 56.
        assert_eq!(grip_under(all, (15.0, 270.0), window, 2.0), Some(Grip::Left));
        assert_eq!(grip_under(all, (17.0, 270.0), window, 2.0), None);
        assert_eq!(grip_under(all, (50.0, 10.0), window, 2.0), Some(Grip::TopLeft));
        // Une échelle illisible vaut 1.
        assert_eq!(grip_under(all, (7.0, 270.0), window, 0.0), Some(Grip::Left));
    }
}
