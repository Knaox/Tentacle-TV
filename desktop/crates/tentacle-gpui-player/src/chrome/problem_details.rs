//! Les DÉTAILS techniques d'un échec, repliés (`ProblemDetails.tsx`, ton `player`) : un mot pour les
//! ouvrir, les lignes en petit, et « Copier » — la trace à transmettre à l'administrateur. Jamais un
//! jeton : le moteur les a masqués.

use gpui::{Div, InteractiveElement, ParentElement, Stateful, Styled, div, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::problem_screen::ProblemScreen;
use super::tokens::tabular_nums;

/// Les détails repliés : le mot qui les ouvre, puis les lignes et « Copier ».
pub(super) fn details(screen: &ProblemScreen, toggle: Stateful<Div>, copy: Stateful<Div>) -> Option<Div> {
    if screen.text.details.is_empty() {
        return None;
    }
    let caret = icon(Icon::CaretDown, px(14.0), hex_alpha(0xFFFFFF, 0.55));
    let caret = if screen.details_open {
        caret.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)))
    } else {
        caret
    };
    let toggle = toggle
        .min_h(px(44.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(hex_alpha(0xFFFFFF, 0.55))
        .hover(|style| style.text_color(hex_alpha(0xFFFFFF, 0.8)))
        .child(screen.details_label.clone())
        .child(caret)
        .children(bench::probe("player.problem-details"));
    let mut column = div().flex().flex_col().items_start().w_full().child(toggle);
    if screen.details_open {
        let (box_border, box_fill, body) = (
            hex_alpha(0xFFFFFF, 0.15),
            hex_alpha(0xFFFFFF, 0.06),
            hex_alpha(0xFFFFFF, 0.75),
        );
        let lines = screen.text.details.iter().map(|line| {
            div()
                .w_full()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .font_features(tabular_nums())
                .text_color(body)
                .child(line.clone())
        });
        let copy_icon = if screen.copied { Icon::Check } else { Icon::Copy };
        let copy = copy
            .mt(px(8.0))
            .min_h(px(36.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(theme::RADIUS_PILL)
            .border_1()
            .border_color(box_border)
            .bg(box_fill)
            .hover(|style| style.bg(hex_alpha(0xFFFFFF, 0.1)))
            .cursor_pointer()
            .text_size(px(13.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(body)
            .child(icon(copy_icon, px(14.0), body))
            .child(screen.copy_label.clone())
            .children(bench::probe("player.problem-copy"));
        column = column.child(
            div()
                .w_full()
                .max_w(px(576.0))
                .flex()
                .flex_col()
                .items_start()
                .p(px(12.0))
                .rounded(theme::RADIUS_LG)
                .border_1()
                .border_color(box_border)
                .bg(box_fill)
                .children(lines)
                .child(copy),
        );
    }
    Some(column)
}
