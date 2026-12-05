//! La pastille « Suggestion » d'un titre que la lecture continue a mis dans la file (M-17, vague 4M) : discrète,
//! à l'accent d'Octave, sans pointeur — elle dit seulement que l'utilisateur ne l'a pas choisi.

use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;

use crate::theme as oc;

pub fn mark() -> Div {
    let oc = oc::palette();
    div()
        .flex_none()
        .px(px(6.0))
        .py(px(1.0))
        .rounded_full()
        .bg(oc.accent_soft)
        .text_color(oc.accent)
        .text_size(px(11.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(t!("music:suggestions.badge"))
}
