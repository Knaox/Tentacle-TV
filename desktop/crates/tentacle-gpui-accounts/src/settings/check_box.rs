//! La case à cocher des dialogues de la Famille (`CHECKBOX`) : 16, cochée à l'accent, la coche blanche.
use gpui::{Div, ParentElement, Styled, div, prelude::*, px};
use tentacle_gpui_kit::{Icon, icon, theme};

pub(super) fn check(on: bool, enabled: bool) -> Div {
    let p = theme::palette();
    div()
        .size(px(16.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(if on { p.accent } else { p.border_strong })
        .when(on, |b| b.bg(p.accent))
        .when(!enabled, |b| b.opacity(0.6))
        .children(on.then(|| icon(Icon::Check, px(12.0), theme::hex(0xFFFFFF))))
}
