//! Les ZONES DE COMMANDE d'une carte (H-3, `pointerSpot` de la référence) : un pointeur posé sur une commande du
//! survol (le plateau, les étoiles), ou entre deux de ses boutons, ne lance JAMAIS l'aperçu ; il ne part que sur
//! l'image. La carte relève ses zones à chaque dessin (`TitleCard::control_zone`).
use gpui::{Bounds, Pixels, Point};

/// Les zones d'une carte : `STARS` (les étoiles), `TRAY` (le plateau).
pub type Zones = [Option<Bounds<Pixels>>; 2];
pub const STARS: usize = 0;
pub const TRAY: usize = 1;

/// Le pointeur est-il sur une commande ? Seulement DANS le cadre de la carte (`frame` ; inconnu :
/// les zones seules décident) — une zone relevée à une image d'avant ne déborde pas.
pub fn on_control(zones: &Zones, frame: Option<Bounds<Pixels>>, position: Point<Pixels>) -> bool {
    frame.is_none_or(|frame| frame.contains(&position)) && zones.iter().flatten().any(|zone| zone.contains(&position))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn a_pointer_on_the_tray_is_on_a_control() {
        let zones = [None, Some(rect(10.0, 200.0, 120.0, 40.0))];
        let frame = Some(rect(0.0, 0.0, 140.0, 250.0));
        assert!(on_control(&zones, frame, point(px(60.0), px(220.0))));
        assert!(!on_control(&zones, frame, point(px(60.0), px(100.0))));
    }

    #[test]
    fn a_zone_outside_the_frame_does_not_count() {
        let zones = [Some(rect(0.0, 0.0, 300.0, 300.0)), None];
        assert!(!on_control(
            &zones,
            Some(rect(0.0, 0.0, 100.0, 100.0)),
            point(px(150.0), px(50.0))
        ));
        assert!(on_control(&zones, None, point(px(150.0), px(50.0))));
    }

    #[test]
    fn no_zone_no_control() {
        assert!(!on_control(&[None, None], None, point(px(1.0), px(1.0))));
    }
}
