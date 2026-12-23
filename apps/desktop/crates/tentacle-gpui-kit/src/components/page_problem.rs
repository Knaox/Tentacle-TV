//! Une PAGE qui n'a pas pu s'afficher, avec ses gestes à elle (une fiche) : le grand incident
//! (`trouble`) — QUOI, POURQUOI, une aide, une à trois actions (la principale d'abord), les détails
//! repliés avec « Copier ». Jamais une page blanche ni un code brut : le message vient de la règle
//! commune du moteur (`page_problem_of_refusal` : le refus de la porte → la cause → les mots).
use gpui::{AnyElement, App, ClipboardItem, Div, ElementId, SharedString, Window, div, prelude::*, px};
use tentacle_client::{ProblemActionKey, ProblemModel, ProblemValue, detail_text, js_number_string, problem_copy_text};

use super::trouble::{Kept, Room, SEA, Trouble, is_silence, measured, scene};
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::icons::{Icon, icon};
use crate::{bench, i18n, page, theme};

pub(super) fn translate(key: &str, values: &[(String, String)]) -> String {
    let values: Vec<(&str, String)> = values
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect();
    i18n::tr_with(key, &values)
}

pub(super) fn values_of(model: &ProblemModel) -> Vec<(String, String)> {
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

/// L'incident, de toute la page. `on_action` reçoit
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
    let silent = is_silence(&model.reason_key);
    let kept = silent.then(|| {
        window.use_keyed_state(
            ElementId::Name(SharedString::from(format!("{id}.kept"))),
            cx,
            |_, cx| Kept::read(cx),
        )
    });
    // Des titres sont ici : c'est le premier geste, les autres passent derrière.
    let offer = kept.and_then(|kept| kept.read(cx).offer());
    let leads = offer.is_some();
    let actions = model.actions.iter().enumerate().map(|(index, action)| {
        let key = action.key;
        let on_action = on_action.clone();
        Button::new(
            ElementId::Name(SharedString::from(format!("{id}.action-{index}"))),
            i18n::tr(&action.label_key),
        )
        .variant(if index == 0 && !leads {
            ButtonVariant::Solid
        } else {
            ButtonVariant::Soft
        })
        .size(ButtonSize::Large)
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
    if silent {
        theme::film::show_skin(SEA, cx);
    }
    let mut lines = vec![translate(&model.reason_key, &values)];
    lines.extend(model.hint_key.as_ref().map(|key| translate(key, &values)));
    let mut actions: Vec<AnyElement> = actions.map(IntoElement::into_any_element).collect();
    if let Some((says, button)) = offer {
        lines.push(says);
        actions.insert(0, button);
    }
    let trouble = Trouble {
        title: if silent {
            i18n::tr("mue:trouble.seaSilent").into()
        } else {
            translate(&model.title_key, &[]).into()
        },
        lines,
        actions,
        below: Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_start()
                .child(toggle)
                .children(details)
                .into_any_element(),
        ),
        dimmed: silent,
    };
    // La page passe ou non sous la colonne : le texte commence après elle, à la marge des pages.
    measured("page-problem-room", window, cx, move |room, window, cx| {
        let left = page::PAD_LEFT;
        let room = Room {
            left: room.left + left,
            width: room.width - left,
            ..room
        };
        scene(trouble, room, window, cx).into_any_element()
    })
}
