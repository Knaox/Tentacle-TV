//! LE VOILE d'une fiche : ses mots se lisent sur n'importe quelle image.
use gpui::{Div, Rgba, div, linear_color_stop, linear_gradient, prelude::*, relative};
use tentacle_gpui_kit::theme;

/// Le voile d'une fiche : l'image s'enfonce dans le fond de la feuille, par le bas et par la gauche.
pub(super) fn sheet_veil(radius: gpui::Pixels) -> [Div; 3] {
    let page = theme::palette().surface_0;
    let stop = |a: f32, at: f32| linear_color_stop(Rgba { a, ..page }, at);
    let band = || div().absolute().left_0().right_0();
    [
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(0.62))
            .rounded_tl(radius)
            .bg(linear_gradient(90.0, stop(0.62, 0.0), stop(0.0, 1.0))),
        band()
            .bottom(relative(0.36))
            .h(relative(0.34))
            .bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.62, 1.0))),
        band()
            .bottom_0()
            .h(relative(0.36))
            .bg(linear_gradient(180.0, stop(0.62, 0.0), stop(1.0, 0.92))),
    ]
}
