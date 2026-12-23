//! Le CADRE d'une carte (`.g`, « Mue ») : la signature du catalogue, à UN endroit. Au survol la carte SE
//! LÈVE de 6 points, cerclée de la couleur vive de son film, une ombre dessous. Sa place ne bouge pas.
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
    /// L'échelle d'une carte survolée : elle se lève, elle ne grandit pas.
    pub fn of_hover(_: f32) -> Self {
        Self(1.0)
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

/// De combien la carte se lève.
const LIFT: f32 = 6.0;
/// Le cercle du survol.
const RING: f32 = 2.5;

/// L'ombre portée et le cercle du survol, à leur avancée : ils existent seulement pendant lui.
fn halo(hover: f32) -> Option<Div> {
    let accent = theme::palette().accent;
    let shadow = |color: gpui::Rgba, y: f32, blur: f32, spread: f32| gpui::BoxShadow {
        color: color.into(),
        offset: gpui::point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    (hover > 0.001).then(|| {
        div()
            .absolute()
            .inset_0()
            .rounded(theme::RADIUS_LG)
            .opacity(hover)
            .shadow(vec![
                shadow(theme::hex_alpha(0x000000, 0.8), 22.0, 40.0, -18.0),
                shadow(accent, 0.0, 0.0, RING),
            ])
    })
}

/// Le cadre : la boîte de repos (qui tient la place), et dedans l'affiche levée, puis les calques dans
/// l'ordre de peinture — chacun DÉCOUPÉ par `clip()` s'il touche un bord (l'image : `clip().image(…)` ; un
/// aplat : `clip().fill()`).
pub fn card_frame(spec: FrameSpec, layers: impl IntoIterator<Item = AnyElement>) -> Div {
    let (width, height) = (spec.size.width, spec.size.height);
    let visual = div()
        .absolute()
        .left_0()
        .top(px(-LIFT * spec.hover))
        .w(width)
        .h(height)
        .opacity(spec.opacity)
        .children(halo(spec.hover))
        .child(
            div()
                .relative()
                .size_full()
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .children(layers),
        );
    // Posée en ABSOLU sur la carte : la légende, peinte avant, reçoit l'ombre du survol.
    div().absolute().top_0().left_0().w(width).h(height).child(visual)
}
