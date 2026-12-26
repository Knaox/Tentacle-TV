//! LE DÉGRADÉ DES GESTES PRINCIPAUX, tel que GPUI le peint : il part de la teinte du thème et finit dans la
//! couleur du film à l'écran. La règle est au moteur (`appearance::Action`).
use gpui::Rgba;
use tentacle_client::appearance as rule;

use super::repaint::{paint, plain};

/// Le remplissage d'un geste principal : un dégradé, et l'encre qui s'y lit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub start: Rgba,
    pub end: Rgba,
    pub ink: Rgba,
}

impl From<rule::Action> for Action {
    fn from(action: rule::Action) -> Self {
        Self {
            start: paint(action.start),
            end: paint(action.end),
            ink: paint(action.ink),
        }
    }
}

impl Action {
    fn rule(self) -> rule::Action {
        rule::Action {
            start: plain(self.start),
            end: plain(self.end),
            ink: plain(self.ink),
        }
    }

    /// La couleur du dégradé à `t` (0 → 1), par le plus court chemin des TEINTES.
    pub fn at(self, t: f32) -> Rgba {
        paint(self.rule().at(t))
    }

    /// Les deux bouts d'un dégradé en LIGNE DROITE (celui de GPUI : deux arrêts, pas de teintes), arrêtés avant
    /// le gris. Le dégradé entier : `paint::action_fill`.
    pub fn straight(self) -> (Rgba, Rgba) {
        let (start, end) = self.rule().straight();
        (paint(start), paint(end))
    }
}
