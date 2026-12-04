//! L'APPUI sur la bulle (ou l'en-tête) du chat : un clic OUVRE, un glisser DÉPLACE — jamais les
//! deux, et jamais un déplacement pour un simple clic. La règle de la référence (`ChatOverlay.tsx`,
//! le glisser de framer : trois points de course avant de saisir), PURE — le pointeur est donné,
//! en points de la fenêtre. Elle vivait dans le bureau GPUI (`wt/chat/placement.rs`), où l'appui
//! SAISISSAIT la bulle tout de suite : le relâcher d'un clic tombait sur la surface de capture du
//! glisser, et le panneau ne s'ouvrait pas (K-12, vague 4K).
//!
//! Aucune parité TypeScript : la règle d'origine est un composant (framer-motion), pas une fonction.

/// La course (points, sur un axe) au-delà de laquelle un appui devient un glisser — le seuil de framer.
pub const WT_CHAT_DRAG_THRESHOLD: f64 = 3.0;

/// Comment un appui s'est terminé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WtChatPressEnd {
    /// Relâché sans avoir quitté le seuil : un CLIC (la bulle ouvre le panneau).
    Click,
    /// Relâché après un glisser : la chose est posée où elle est, rien ne s'ouvre.
    Drop,
}

/// Un appui en cours, de l'enfoncement au relâcher.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WtChatPress {
    from: (f64, f64),
    dragging: bool,
}

impl WtChatPress {
    /// Le bouton s'enfonce en (`x`, `y`) : rien ne bouge encore.
    pub fn start(x: f64, y: f64) -> Self {
        Self {
            from: (x, y),
            dragging: false,
        }
    }

    /// Le pointeur est en (`x`, `y`), bouton tenu. Rend la course depuis l'enfoncement une fois le
    /// seuil passé (et ensuite toujours : revenir sous le seuil ne refait pas un clic) ; `None` tant
    /// que l'appui peut encore être un clic — rien ne doit bouger.
    pub fn moved(&mut self, x: f64, y: f64) -> Option<(f64, f64)> {
        let (dx, dy) = (x - self.from.0, y - self.from.1);
        if dx.abs() > WT_CHAT_DRAG_THRESHOLD || dy.abs() > WT_CHAT_DRAG_THRESHOLD {
            self.dragging = true;
        }
        self.dragging.then_some((dx, dy))
    }

    /// Le seuil a été passé : la chose suit le pointeur.
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Le bouton se relâche.
    pub fn end(self) -> WtChatPressEnd {
        if self.dragging {
            WtChatPressEnd::Drop
        } else {
            WtChatPressEnd::Click
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_released_in_place_is_a_click() {
        let press = WtChatPress::start(100.0, 200.0);
        assert!(!press.is_dragging());
        assert_eq!(press.end(), WtChatPressEnd::Click);
    }

    #[test]
    fn a_tremor_under_the_threshold_moves_nothing_and_stays_a_click() {
        let mut press = WtChatPress::start(100.0, 200.0);
        assert_eq!(press.moved(102.0, 198.5), None);
        assert_eq!(
            press.moved(103.0, 203.0),
            None,
            "le seuil lui-même n'est pas un glisser"
        );
        assert_eq!(press.end(), WtChatPressEnd::Click);
    }

    #[test]
    fn past_the_threshold_on_either_axis_it_drags_from_the_press_point() {
        let mut press = WtChatPress::start(100.0, 200.0);
        assert_eq!(press.moved(100.0, 203.5), Some((0.0, 3.5)));
        assert!(press.is_dragging());
        assert_eq!(press.moved(60.0, 150.0), Some((-40.0, -50.0)));
        assert_eq!(press.end(), WtChatPressEnd::Drop);
    }

    #[test]
    fn coming_back_under_the_threshold_does_not_make_a_click_again() {
        let mut press = WtChatPress::start(100.0, 200.0);
        assert!(press.moved(110.0, 200.0).is_some());
        assert_eq!(press.moved(100.5, 200.0), Some((0.5, 0.0)));
        assert_eq!(press.end(), WtChatPressEnd::Drop);
    }
}
