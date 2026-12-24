//! LA BARRE QUI FLOTTE au pied d'une page : une sélection en cours (« 3 sélectionnés », ses gestes), un
//! ajout en lot. La matière des menus, une seule forme : il y en avait six.
//!
//! ```ignore
//! float_bar::at_foot(px(24.0), float_bar::bar("list.selection").child(float_bar::count("3 sélectionnés")).child(gestes))
//! ```
use gpui::{Div, ElementId, Pixels, SharedString, Styled, div, prelude::*, px};

use super::Floats;
use crate::glass::{self, GlassSpec, GlassSurface};
use crate::paint::frost::Grade;
use crate::theme::{self, WEIGHT_SEMIBOLD};

const RADIUS: f32 = 24.0;

/// La barre : elle arrête le clic et le survol de ce qu'elle couvre (H-29) ; trop étroite, elle passe à la
/// ligne.
pub fn bar(id: impl Into<ElementId>) -> GlassSurface {
    glass::surface(id, GlassSpec::surface().radius(RADIUS))
        .floats()
        .max_w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(20.0))
        .gap_y(px(8.0))
        .py(px(8.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .plate(px(RADIUS), Grade::Deep)
        .shadow(theme::shadow_dropdown())
        .text_color(theme::palette().text_primary)
}

/// Ce qui est choisi (« 3 sélectionnés »).
pub fn count(text: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text.into())
}

/// Les gestes de la barre, côte à côte.
pub fn gestures() -> Div {
    div().flex().flex_wrap().items_center().gap(px(6.0))
}

/// Un filet entre deux familles de gestes.
pub fn rule() -> Div {
    div()
        .flex_none()
        .w(px(1.0))
        .h(px(22.0))
        .mx(px(4.0))
        .bg(theme::palette().border_subtle)
}

/// Sa place : au pied de la page, au milieu.
pub fn at_foot(bottom: Pixels, bar: impl IntoElement) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(bottom)
        .px(px(16.0))
        .flex()
        .justify_center()
        .child(bar)
}
