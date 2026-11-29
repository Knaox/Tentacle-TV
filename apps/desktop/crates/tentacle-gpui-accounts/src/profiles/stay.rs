//! `StayOnDeviceToggle.tsx` : « Ne plus proposer à la prochaine ouverture ».
use gpui::{Context, Div, ParentElement, Styled, div, prelude::*, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::screen::WhoIsWatching;

impl WhoIsWatching {
    /// `StayOnDeviceToggle` : la case (20, rayon 6) et sa phrase dans une pilule de 44 ; dessous,
    /// l'explication quand elle est cochée (40 réservés).
    pub(super) fn stay_toggle(&self, checked: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let hidden = self.entering.is_some();
        let boxed = div()
            .size(px(20.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .map(|check| {
                if checked {
                    check.bg(p.accent).child(icon(Icon::CheckBold, px(14.0), p.on_accent))
                } else {
                    check.border(px(1.5)).border_color(p.fill_strong)
                }
            });
        div()
            .flex()
            .flex_col()
            .items_center()
            .when(hidden, |toggle| toggle.opacity(0.0))
            .child(
                div()
                    .id("profiles.stay")
                    .relative()
                    .children(bench::probe("profiles.stay"))
                    .h(px(44.0))
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .when(!hidden, |label| {
                        label
                            .cursor_pointer()
                            .hover(|style| style.bg(p.fill_soft).text_color(p.text_primary))
                            .on_click(cx.listener(|view, _, _, cx| view.toggle_stay(cx)))
                    })
                    .child(boxed)
                    .child(t!("profilePicker:stayOnDevice")),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .min_h(px(40.0))
                    .max_w(px(384.0))
                    .text_center()
                    .text_size(px(12.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .children(checked.then(|| t!("profilePicker:stayOnDeviceHint"))),
            )
    }
}
