//! « Ne plus proposer à la prochaine ouverture » : la case, au pied des profils, et ce qu'elle entraîne
//! dès qu'elle est cochée.
use gpui::{Context, Div, ParentElement, Rgba, Styled, div, prelude::*, px};
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::screen::WhoIsWatching;

impl WhoIsWatching {
    /// La case (20, coins de 7) et sa phrase dans une pilule sombre : elle se pose sur les portraits.
    pub(super) fn stay_toggle(&self, checked: bool, cx: &mut Context<Self>) -> Div {
        // Sur une image, toujours l'habit sombre.
        let p = theme::palette_of(ThemeMode::Dark);
        let boxed = div()
            .size(px(20.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.0))
            .map(|check| {
                if checked {
                    check.bg(p.accent).child(icon(Icon::CheckBold, px(14.0), p.on_accent))
                } else {
                    check.border_2().border_color(p.text_tertiary)
                }
            });
        let pill = div()
            .id("profiles.stay")
            .relative()
            .children(bench::probe("profiles.stay"))
            .min_h(px(44.0))
            .max_w(px(620.0))
            .px(px(18.0))
            .py(px(9.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(px(22.0))
            .bg(Rgba { a: 0.72, ..p.surface_1 })
            .cursor_pointer()
            .hover(move |style| style.bg(Rgba { a: 0.9, ..p.surface_2 }))
            .on_click(cx.listener(|view, _, _, cx| view.toggle_stay(cx)))
            .child(boxed)
            .child(
                div()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(t!("profilePicker:stayOnDevice"))
                    .children(checked.then(|| {
                        div()
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .text_color(p.text_secondary)
                            .child(t!("profilePicker:stayOnDeviceHint"))
                    })),
            );
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(20.0))
            .px(px(24.0))
            .flex()
            .justify_center()
            .child(pill)
    }
}
