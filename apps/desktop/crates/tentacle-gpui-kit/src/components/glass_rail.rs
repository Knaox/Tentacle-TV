//! L'habit d'un RAIL de rubriques (réglages, administration) : celui de la colonne — la rubrique ouverte
//! porte le dégradé de la maison en transparence. Posé à même la page, sans plaque : le verre est à ce
//! qui flotte. Le cadre entier, pour un écran neuf : `SettingsShell`.
use gpui::{Background, BoxShadow, Div, Pixels, Rgba, px};

use crate::theme;

/// L'encre et les formes des lignes d'un rail.
pub struct RailInk {
    pub text: Rgba,
    pub text_active: Rgba,
    pub label: Rgba,
    pub hover: Rgba,
    pub radius: Pixels,
    /// La ligne choisie : son remplissage, et une ombre (aucune).
    pub selected: Option<(Background, Vec<BoxShadow>)>,
}

impl RailInk {
    pub fn current() -> Self {
        let p = theme::palette();
        Self {
            text: p.text_secondary,
            text_active: p.text_primary,
            label: p.text_tertiary,
            hover: p.fill_subtle,
            radius: px(11.0),
            selected: Some((theme::nav_current(), Vec::new())),
        }
    }
}

/// Le rail, tel quel (il avait une plaque de verre avant la « Mue »).
pub fn plate(rail: Div) -> Div {
    rail
}
