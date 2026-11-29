//! LA DÉCOUPE d'une carte : tout calque d'une carte suit l'arrondi de la carte.
//!
//! GPUI ne rogne un enfant qu'en RECTANGLE : `ContentMask` n'a pas de rayon, et
//! `rounded(r).overflow_hidden()` laisse dépasser les coins de tout calque qui touche un bord du
//! cadre — un voile, un bandeau, une image zoomée y redevenaient carrés (G-1, 29/11 : les cartes de
//! la page de demandes). Le web rogne d'office (`overflow: hidden` suit `border-radius`) ; ici chaque calque PORTE
//! les coins de la carte qu'il touche. Un calque collé à un bord se pose donc par cette découpe,
//! jamais par un `rounded` recopié :
//!
//! ```ignore
//! let clip = CardClip::new(theme::RADIUS_LG);
//! frame.child(clip.fill().bg(voile))            // tout le cadre
//!      .child(clip.bottom(px(24.0)).bg(plaque)) // un bandeau au pied
//! ```
//!
//! Un calque qui ne touche AUCUN bord (une pastille, une note) garde sa propre forme. Un calque
//! posé à quelques points d'un bord sans le toucher ne peut pas suivre l'arc : on le colle au bord
//! (sa bordure, son filet DANS lui), comme le bandeau d'état de la page de demandes (`StateBadge`, `band`).
use gpui::{Corners, Div, Length, Pixels, Styled, div, px};

use crate::images::ImageBox;

/// La découpe d'un cadre de carte de rayon `radius`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardClip {
    radius: Pixels,
}

impl CardClip {
    pub fn new(radius: Pixels) -> Self {
        Self { radius }
    }

    pub fn radius(self) -> Pixels {
        self.radius
    }

    /// Les coins d'un calque qui touche le haut et/ou le bas du cadre, sur toute sa largeur.
    pub fn corners(self, top: bool, bottom: bool) -> Corners<Pixels> {
        let at = |touches: bool| if touches { self.radius } else { px(0.0) };
        Corners {
            top_left: at(top),
            top_right: at(top),
            bottom_right: at(bottom),
            bottom_left: at(bottom),
        }
    }

    /// L'image d'une carte, aux coins du cadre (elle le remplit ; zoomée, elle reste coupée à l'arc).
    pub fn image(self, image: ImageBox) -> ImageBox {
        image.rounded(self.radius)
    }

    /// Un calque sur TOUT le cadre (image, voile, liseré, plateau).
    pub fn fill(self) -> Div {
        self.shape(div().absolute().inset_0(), true, true)
    }

    /// Un calque collé au HAUT du cadre, sur sa largeur, de hauteur `height`.
    pub fn top(self, height: impl Into<Length>) -> Div {
        self.shape(
            div().absolute().top_0().left_0().right_0().h(height.into()),
            true,
            false,
        )
    }

    /// Un calque collé au BAS du cadre, sur sa largeur, de hauteur `height`.
    pub fn bottom(self, height: impl Into<Length>) -> Div {
        self.shape(
            div().absolute().bottom_0().left_0().right_0().h(height.into()),
            false,
            true,
        )
    }

    /// Un calque collé au bord GAUCHE du cadre, sur sa hauteur, de largeur `width`.
    pub fn left(self, width: impl Into<Length>) -> Div {
        let layer = div().absolute().top_0().bottom_0().left_0().w(width.into());
        layer.rounded_tl(self.radius).rounded_bl(self.radius)
    }

    /// Le cadre lui-même descendu de `inset` du bas (un voile qui s'arrête au-dessus d'un bandeau) :
    /// il garde les coins du HAUT seulement — le bas tombe sur le bandeau, pas sur un bord.
    pub fn above(self, inset: Pixels) -> Div {
        let touches_bottom = inset <= px(0.0);
        self.shape(
            div().absolute().top_0().left_0().right_0().bottom(inset),
            true,
            touches_bottom,
        )
    }

    fn shape(self, layer: Div, top: bool, bottom: bool) -> Div {
        let corners = self.corners(top, bottom);
        layer
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_br(corners.bottom_right)
            .rounded_bl(corners.bottom_left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_takes_the_corners_of_the_edges_it_touches() {
        let clip = CardClip::new(px(12.0));
        let full = clip.corners(true, true);
        assert_eq!(full.top_left, px(12.0));
        assert_eq!(full.bottom_right, px(12.0));
        let foot = clip.corners(false, true);
        assert_eq!(foot.top_left, px(0.0));
        assert_eq!(foot.top_right, px(0.0));
        assert_eq!(foot.bottom_left, px(12.0));
        assert_eq!(foot.bottom_right, px(12.0));
        let head = clip.corners(true, false);
        assert_eq!(head.bottom_left, px(0.0));
        assert_eq!(head.top_right, px(12.0));
    }
}
