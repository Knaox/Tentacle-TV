//! LE PARCOURS d'un élément (`journey`) : un ruban d'étapes, bout à bout — faites, celle où il en est, à venir ; une
//! étape qui coince est au ton du danger. En grand, chaque étape dit son nom, et la phrase de la suite le suit.
use gpui::{Div, div, prelude::*, px};
use tentacle_client::{ViewJourney, ViewStepState};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_MEDIUM};

/// Le ruban ; `named` : avec le nom de chaque étape et la phrase de la suite.
pub(super) fn ribbon(journey: &ViewJourney, named: bool) -> Div {
    let p = theme::palette();
    let last = journey.steps.len().saturating_sub(1);
    let steps = journey.steps.iter().enumerate().map(|(index, step)| {
        let current = matches!(step.state, ViewStepState::Current | ViewStepState::Error);
        let bar = div()
            .w_full()
            .h(px(if named { 6.0 } else { 4.0 }))
            // Les bouts du ruban sont ronds, ses jointures droites : un seul trait en quatre temps.
            .when(index == 0, |bar| bar.rounded_l(theme::RADIUS_PILL))
            .when(index == last, |bar| bar.rounded_r(theme::RADIUS_PILL));
        let bar = match step.state {
            ViewStepState::Done => bar.bg(p.accent),
            ViewStepState::Current => bar.bg(theme::cta_brand_gradient()),
            ViewStepState::Error => bar.bg(p.status_error),
            ViewStepState::Todo => bar.bg(p.fill_soft),
        };
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(bar)
            .when(named, |cell| {
                cell.child(
                    div()
                        .truncate()
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .font_weight(if current { WEIGHT_650 } else { WEIGHT_MEDIUM })
                        .text_color(match step.state {
                            ViewStepState::Todo => p.text_tertiary,
                            ViewStepState::Error => p.status_error,
                            ViewStepState::Current => p.text_primary,
                            ViewStepState::Done => p.text_secondary,
                        })
                        .child(step.label.clone()),
                )
            })
    });
    let ribbon = div().w_full().flex().gap(px(3.0)).children(steps);
    let hint = journey.hint.clone().filter(|_| named).map(|hint| {
        div()
            .text_size(px(15.0))
            .line_height(px(21.0))
            .font_weight(WEIGHT_650)
            .text_color(p.accent)
            .child(hint)
    });
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(ribbon)
        .children(hint)
}
