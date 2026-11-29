//! Le CADRE d'une carte — `CardFrame.tsx` et `.media-tile` (`theme/cards.css`) : la signature du
//! catalogue, à UN endroit. Au survol la carte grandit de 3 % SUR PLACE (`--card-hover-scale`) et
//! son élévation passe de `--elev-1` à `--elev-card-hover`, deux ombres en fondu croisé. Aucun
//! contour.
//!
//! GPUI n'a pas de `transform` : l'échelle se rend par la MISE EN PAGE. La place de la carte dans
//! sa rangée ne bouge pas (une boîte de la taille de repos) ; le cadre, posé dessus en absolu,
//! grandit autour de son centre, et tout ce qu'il porte est dessiné à l'échelle (`Scale`).
use gpui::{AnyElement, Div, Pixels, Size, div, prelude::*, px};

use crate::theme;

/// La DÉCOUPE du cadre (`clip.rs`) : chaque calque posé dans `card_frame` qui touche un bord passe
/// par elle — GPUI ne rogne qu'en rectangle, le cadre ne peut pas arrondir ses calques lui-même.
pub fn clip() -> super::clip::CardClip {
    super::clip::CardClip::new(theme::RADIUS_LG)
}

/// L'échelle du cadre à cet instant : chaque cote d'un calque passe par elle (`s.px(7.0)`).
#[derive(Clone, Copy, Debug)]
pub struct Scale(pub f32);

impl Scale {
    /// L'échelle du cadre pour un survol avancé de `hover` (0 au repos, 1 survolé).
    pub fn of_hover(hover: f32) -> Self {
        Self(1.0 + (theme::CARD_HOVER_SCALE - 1.0) * hover)
    }

    pub fn px(self, value: f32) -> Pixels {
        px(value * self.0)
    }
}

/// Ce qu'il faut pour dessiner un cadre.
#[derive(Clone, Copy, Debug)]
pub struct FrameSpec {
    /// La taille de REPOS de l'image (la place de la carte dans sa rangée).
    pub size: Size<Pixels>,
    /// L'avancée du survol, déjà passée par sa courbe (0 → 1).
    pub hover: f32,
    /// L'opacité du cadre : 0 quand la mini-carte d'aperçu a pris sa place (`concealed`).
    pub opacity: f32,
}

/// Une ombre des jetons sur son calque, à cette opacité — jamais une ombre animée : les deux
/// existent, seule leur opacité change (`.media-tile::before`, `::after`).
fn shadow_layer(shadow: Vec<gpui::BoxShadow>, opacity: f32) -> Option<Div> {
    (opacity > 0.001).then(|| {
        div()
            .absolute()
            .inset_0()
            .rounded(theme::RADIUS_LG)
            .shadow(shadow)
            .opacity(opacity)
    })
}

/// Le cadre : la boîte de repos (qui tient la place), et dedans le cadre à l'échelle avec ses
/// deux ombres, puis les calques dans l'ordre de peinture — chacun DÉCOUPÉ par `clip()` s'il touche
/// un bord (l'image : `clip().image(…)` ; un aplat : `clip().fill()`).
pub fn card_frame(spec: FrameSpec, layers: impl IntoIterator<Item = AnyElement>) -> Div {
    let scale = Scale::of_hover(spec.hover);
    let (width, height) = (spec.size.width, spec.size.height);
    let (scaled_w, scaled_h) = (width * scale.0, height * scale.0);
    let shadows = theme::shadows();
    let visual = div()
        .absolute()
        .left((width - scaled_w) / 2.0)
        .top((height - scaled_h) / 2.0)
        .w(scaled_w)
        .h(scaled_h)
        .opacity(spec.opacity)
        .children(shadow_layer(theme::box_shadow(shadows.elev_1), 1.0 - spec.hover))
        .children(shadow_layer(theme::box_shadow(shadows.elev_card_hover), spec.hover))
        .child(
            div()
                .relative()
                .size_full()
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .children(layers),
        );
    // Posée en ABSOLU sur la carte : la légende, peinte avant, reçoit l'ombre du survol — comme
    // sur le web, où le cadre transformé se peint après le texte qui le suit.
    div().absolute().top_0().left_0().w(width).h(height).child(visual)
}
