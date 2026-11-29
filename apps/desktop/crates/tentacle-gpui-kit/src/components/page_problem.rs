//! Une PAGE qui n'a pas pu s'afficher (`PageProblem.tsx`, `ProblemPanel.tsx` ton « page »,
//! `ProblemDetails.tsx`) : la mascotte, puis le message centré à largeur de lecture — QUOI, POURQUOI,
//! une aide, une à trois actions (la principale d'abord), les détails repliés avec « Copier ».
//! Jamais une page blanche ni un code brut : le message vient de la règle commune du moteur
//! (`page_problem_of_refusal` : le refus de la porte → la cause → les mots).
//!
//! Écart (celui de `not_found.rs`) : la mascotte de la référence PLEURE ; ici le poulpe de la marque.
use gpui::{App, ClipboardItem, Div, ElementId, SharedString, Window, div, prelude::*, px};
use tentacle_client::{ProblemActionKey, ProblemModel, ProblemValue, detail_text, js_number_string, problem_copy_text};

use crate::components::{Button, ButtonVariant};
use crate::icons::{Icon, icon, mascot};
use crate::{bench, i18n, theme};

fn translate(key: &str, values: &[(String, String)]) -> String {
    let values: Vec<(&str, String)> = values
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect();
    i18n::tr_with(key, &values)
}

fn values_of(model: &ProblemModel) -> Vec<(String, String)> {
    model
        .values
        .iter()
        .map(|(name, value)| {
            let text = match value {
                ProblemValue::Text(text) => text.clone(),
                ProblemValue::Number(number) => js_number_string(*number),
            };
            (name.clone(), text)
        })
        .collect()
}

/// Le message plein (`fullScreen`) : il remplit son parent, sur le fond de la page. `on_action` reçoit
/// la clé du geste (`back`, `retry`, `signIn`…).
pub fn page_problem(
    id: &'static str,
    model: &ProblemModel,
    window: &mut Window,
    cx: &mut App,
    on_action: impl Fn(ProblemActionKey, &mut Window, &mut App) + Clone + 'static,
) -> Div {
    let p = theme::palette();
    let values = values_of(model);
    let open = window.use_keyed_state(
        ElementId::Name(SharedString::from(format!("{id}.details"))),
        cx,
        |_, _| false,
    );
    let is_open = *open.read(cx);
    let actions = model.actions.iter().enumerate().map(|(index, action)| {
        let key = action.key;
        let on_action = on_action.clone();
        Button::new(
            ElementId::Name(SharedString::from(format!("{id}.action-{index}"))),
            i18n::tr(&action.label_key),
        )
        .variant(if index == 0 {
            ButtonVariant::Solid
        } else {
            ButtonVariant::Soft
        })
        .on_click(move |_, window, cx| on_action(key, window, cx))
    });
    let toggle = {
        let open = open.clone();
        div()
            .id(ElementId::Name(SharedString::from(format!("{id}.details-toggle"))))
            .children(bench::probe(format!("{id}.details")))
            .min_h(px(44.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .text_size(px(13.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(p.text_tertiary)
            .cursor_pointer()
            .hover(|style| style.text_color(theme::palette().text_secondary))
            .child(i18n::tr(if is_open {
                "errors:detailsHide"
            } else {
                "errors:details"
            }))
            .child(icon(
                if is_open { Icon::CaretUp } else { Icon::CaretDown },
                px(14.0),
                p.text_tertiary,
            ))
            .on_click(move |_, _, cx| {
                open.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                })
            })
    };
    let details = is_open.then(|| {
        let lines = model.details.iter().map(|detail| {
            div()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .text_color(p.text_secondary)
                .child(detail_text(detail, &translate))
        });
        let copy_model = model.clone();
        div()
            .w_full()
            .max_w(px(576.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(p.border_subtle)
            .bg(p.fill_subtle)
            .p(px(12.0))
            .text_left()
            .children(lines)
            .child(
                div()
                    .id(ElementId::Name(SharedString::from(format!("{id}.copy"))))
                    .mt(px(8.0))
                    .min_h(px(36.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_PILL)
                    .border_1()
                    .border_color(p.border_subtle)
                    .text_size(px(13.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .child(i18n::tr("errors:copyDetails"))
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(problem_copy_text(&copy_model, &translate)));
                    }),
            )
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(20.0))
        .px(px(24.0))
        .py(px(64.0))
        .bg(p.surface_0)
        .child(mascot(px(96.0), cx))
        .child(
            div()
                .w_full()
                .max_w(px(576.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(16.0))
                .text_center()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .font_family(theme::FONT_DISPLAY)
                                .text_size(px(24.0))
                                .line_height(px(32.0))
                                .font_weight(theme::WEIGHT_BOLD)
                                .text_color(p.text_primary)
                                .child(translate(&model.title_key, &[])),
                        )
                        .child(
                            div()
                                .text_size(px(16.0))
                                .line_height(px(26.0))
                                .font_weight(theme::WEIGHT_MEDIUM)
                                .text_color(p.text_primary)
                                .child(translate(&model.reason_key, &values)),
                        )
                        .children(model.hint_key.as_ref().map(|key| {
                            div()
                                .text_size(px(14.0))
                                .line_height(px(22.75))
                                .text_color(p.text_secondary)
                                .child(translate(key, &values))
                        })),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(8.0))
                        .children(actions),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(toggle)
                        .children(details),
                ),
        )
}
