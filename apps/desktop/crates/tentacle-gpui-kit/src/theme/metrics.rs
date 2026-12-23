//! Mesures et ombres TYPÉES pour GPUI, tirées des jetons générés (`generated/tokens.rs`).
use gpui::{Background, BoxShadow, ColorSpace, Pixels, linear_color_stop, linear_gradient, point, px};

use super::generated::tokens;
use super::{GradientToken, ShadowLayer, shadows};

pub const RADIUS_XS: Pixels = px(tokens::RADIUS_XS);
pub const RADIUS_SM: Pixels = px(tokens::RADIUS_SM);
pub const RADIUS_MD: Pixels = px(tokens::RADIUS_MD);
pub const RADIUS_LG: Pixels = px(tokens::RADIUS_LG);
pub const RADIUS_XL: Pixels = px(tokens::RADIUS_XL);
pub const RADIUS_2XL: Pixels = px(tokens::RADIUS_2XL);
pub const RADIUS_3XL: Pixels = px(tokens::RADIUS_3XL);
pub const RADIUS_PILL: Pixels = px(9999.0);

/// Ce qu'une page laisse en haut avant son contenu : le bouton de retour y flotte (`.top` de la
/// maquette : 70 en tout, avec les 24 que les pages ajoutent). Le nom date de la barre du haut.
pub const TOPNAV_HEIGHT: Pixels = px(46.0);
/// La marge des pages, de chaque côté (36 : 34 de la maquette à gauche, 40 à droite).
pub const ROW_GUTTER_DESKTOP: Pixels = px(36.0);
/// Le bandeau des feux de macOS au-dessus d'une page SANS colonne, et du lecteur : 38 points ; 0 sous
/// Windows et Linux, où la fenêtre a le VRAI cadre du système. La place d'une page, elle, se lit
/// par `page::place()`.
pub const BAND_HEIGHT: Pixels = px(if cfg!(target_os = "macos") { 38.0 } else { 0.0 });

pub const PRESS_SCALE: f32 = tokens::PRESS_SCALE;
pub const CARD_HOVER_SCALE: f32 = tokens::CARD_HOVER_SCALE;

impl ShadowLayer {
    pub fn to_gpui(&self) -> BoxShadow {
        BoxShadow {
            color: self.color.into(),
            offset: point(px(self.x), px(self.y)),
            // Le CSS donne le flou en « 2σ » ; le shader de GPUI prend l'écart-type σ (il marge de
            // 3 × `blur_radius`) : tel quel, une ombre bavait deux fois trop (relevé de `comptes`).
            blur_radius: px(self.blur / 2.0),
            spread_radius: px(self.spread),
            inset: self.inset,
        }
    }
}

/// Les couches d'un `box-shadow` pour `.shadow(…)`. Le CSS liste la couche du DESSUS en premier ;
/// GPUI peint dans l'ordre donné : on retourne la liste.
pub fn box_shadow(layers: &[ShadowLayer]) -> Vec<BoxShadow> {
    layers.iter().rev().map(ShadowLayer::to_gpui).collect()
}

pub fn elev_1() -> Vec<BoxShadow> {
    box_shadow(shadows().elev_1)
}

pub fn elev_2() -> Vec<BoxShadow> {
    box_shadow(shadows().elev_2)
}

pub fn elev_3() -> Vec<BoxShadow> {
    box_shadow(shadows().elev_3)
}

pub fn shadow_modal() -> Vec<BoxShadow> {
    box_shadow(shadows().shadow_modal)
}

pub fn shadow_dropdown() -> Vec<BoxShadow> {
    box_shadow(shadows().shadow_dropdown)
}

pub fn shadow_sheet() -> Vec<BoxShadow> {
    box_shadow(shadows().shadow_sheet)
}

impl GradientToken {
    /// Un dégradé à deux arrêts (ce que GPUI sait peindre) : le premier et le dernier.
    pub fn to_gpui(&self) -> Background {
        let (from, to) = match (self.stops.first(), self.stops.last()) {
            (Some(from), Some(to)) => (*from, *to),
            _ => return gpui::transparent_black().into(),
        };
        linear_gradient(
            self.angle_deg,
            linear_color_stop(from.0, from.1),
            linear_color_stop(to.0, to.1),
        )
    }
}

/// Le dégradé de l'action principale : du violet (de la teinte du thème) à la couleur du film à
/// l'écran ; sans film, violet → rose. Le bouton du kit le peint mieux (`paint::action_fill`).
pub fn cta_brand_gradient() -> Background {
    let action = super::action();
    linear_gradient(
        112.0,
        linear_color_stop(action.start, 0.0),
        linear_color_stop(action.end, 1.0),
    )
    .color_space(ColorSpace::Oklab)
}

/// La jauge de progression : les mêmes deux bouts, de gauche à droite.
pub fn gauge_gradient() -> Background {
    let action = super::action();
    linear_gradient(
        90.0,
        linear_color_stop(action.start, 0.0),
        linear_color_stop(action.end, 1.0),
    )
    .color_space(ColorSpace::Oklab)
}

/// `.nav.on` : l'entrée COURANTE d'une navigation (la colonne, les rubriques des réglages) — le dégradé
/// de la maison, en transparence ; il ne va jamais jusqu'au film.
pub fn nav_current() -> Background {
    let action = super::in_scope(super::Scope::Frame, super::action);
    linear_gradient(
        100.0,
        linear_color_stop(
            gpui::Rgba {
                a: 0.46,
                ..action.start
            },
            0.0,
        ),
        linear_color_stop(gpui::Rgba { a: 0.3, ..action.end }, 1.0),
    )
    .color_space(ColorSpace::Oklab)
}
