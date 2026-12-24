//! LE FILET DE LUMIÈRE d'une plaque.
use gpui::{BoxShadow, Div, Pixels, div, point, prelude::*, px};

use crate::theme;

/// Le filet de lumière d'une plaque (`inset 0 .5px 0`, `inset 0 0 0 .5px`) : il prend le jour par le
/// haut. PAR-DESSUS la matière.
pub fn rim(radius: Pixels) -> Div {
    let line = |a: f32, y: f32, spread: f32| BoxShadow {
        color: theme::hex_alpha(0xFFFFFF, a).into(),
        offset: point(px(0.0), px(y)),
        blur_radius: px(0.0),
        spread_radius: px(spread),
        inset: true,
    };
    let shadows = vec![line(0.12, 0.0, 0.5), line(0.34, 0.5, 0.0)];
    div().absolute().inset_0().rounded(radius).shadow(shadows)
}
