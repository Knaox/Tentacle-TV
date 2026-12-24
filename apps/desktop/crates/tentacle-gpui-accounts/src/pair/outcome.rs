//! LE RÉSULTAT, net : un signe, une phrase, ce qu'on peut faire ensuite.
use gpui::{AnyElement, Div, ParentElement, Pixels, Styled, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    /// L'appareil est connecté.
    Connected,
    /// « Ce n'est pas moi » : il ne l'est pas, et c'est ce qu'on voulait.
    Denied,
}

/// Un geste abouti : il prend la place du code.
pub(super) fn done(verdict: Verdict, said: String, after: String, width: Pixels, action: AnyElement) -> Div {
    let p = theme::palette();
    let (glyph, ink, ground) = match verdict {
        Verdict::Connected => (Icon::CheckCircleFill, p.status_success_fg, p.status_success_bg),
        Verdict::Denied => (Icon::ShieldCheck, p.text_primary, p.fill_soft),
    };
    div()
        .flex()
        .items_center()
        .gap(px(24.0))
        .p(px(26.0))
        .rounded(px(24.0))
        .bg(p.fill_subtle)
        .child(
            div()
                .size(px(84.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(24.0))
                .bg(ground)
                .child(icon(glyph, px(44.0), ink)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(title(said, TitleSize::D2).max_width(width - px(200.0)).lines(2))
                .child(
                    div()
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .text_color(p.text_secondary)
                        .child(after),
                )
                .child(div().mt(px(8.0)).flex().child(action)),
        )
}

/// Un refus : sous les cases, à côté de ce qu'il faut corriger.
pub(super) fn refused(said: String) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(18.0))
        .py(px(14.0))
        .rounded(px(16.0))
        .bg(p.status_error_bg)
        .child(icon(Icon::WarningCircle, px(22.0), p.status_error_fg))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(16.0))
                .line_height(px(23.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(p.status_error_fg)
                .child(said),
        )
}
