//! Les DÉTAILS techniques d'un échec, repliés : un mot pour les ouvrir, les lignes en petit, et
//! « Copier » — la trace à transmettre à l'administrateur. Jamais un jeton : le moteur les a masqués.

use gpui::{Div, InteractiveElement, ParentElement, Stateful, Styled, div, px};
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;
use tentacle_gpui_kit::{Icon, bench, icon};

use super::buttons::pill;
use super::problem_screen::ProblemScreen;
use super::tokens::{fg, fg_2, fg_3, tabular_nums, veil};

/// Les détails repliés : le mot qui les ouvre, puis les lignes et « Copier ».
pub(super) fn details(screen: &ProblemScreen, toggle: Stateful<Div>, copy: Stateful<Div>) -> Option<Div> {
    if screen.text.details.is_empty() {
        return None;
    }
    let caret = icon(Icon::CaretDown, px(14.0), fg_3());
    let caret = if screen.details_open {
        caret.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)))
    } else {
        caret
    };
    let toggle = toggle
        .min_h(px(44.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(fg_3())
        .hover(|style| style.text_color(fg()))
        .child(screen.details_label.clone())
        .child(caret)
        .children(bench::probe("player.problem-details"));
    let mut column = div().mt(px(8.0)).flex().flex_col().items_start().w_full().child(toggle);
    if screen.details_open {
        let lines = screen
            .text
            .details
            .iter()
            .map(|line| div().w_full().child(line.clone()));
        let copy_icon = if screen.copied { Icon::Check } else { Icon::Copy };
        let label = div()
            .flex()
            .items_center()
            .gap(px(7.0))
            .child(icon(copy_icon, px(15.0), fg()))
            .child(screen.copy_label.clone());
        let copy = pill(copy, label, false)
            .mt(px(12.0))
            .h(px(36.0))
            .px(px(14.0))
            .text_size(px(13.5))
            .children(bench::probe("player.problem-copy"));
        column = column.child(
            div()
                .w_full()
                .max_w(px(640.0))
                .flex()
                .flex_col()
                .items_start()
                .p(px(16.0))
                .rounded(px(16.0))
                .bg(veil())
                .text_size(px(13.0))
                .line_height(px(19.0))
                .font_features(tabular_nums())
                .text_color(fg_2())
                .children(lines)
                .child(copy),
        );
    }
    Some(column)
}
