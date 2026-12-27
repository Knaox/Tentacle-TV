//! Le multi-choix en LISTE À COCHER (29/11, demande de la zone des pages) : dès qu'un choix porte une aide
//! (`hint`), comme « Choisir les saisons » de CEF — une rangée-carte par choix (case, libellé, l'aide
//! dessous) ; un choix `disabled` (une saison déjà là ou demandée) n'a pas de case, il est atténué et
//! son aide passe À DROITE en pastille (l'état) ; à partir de trois choix libres, « Tout ce qui est
//! libre (N) » en tête coche ou décoche tous les libres. Sans aide nulle part : les puces d'avant.
//! Un choix UNIQUE (`select`) à aides : des boutons radio, l'aide sous chaque libellé (CEF).
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{ViewField, ViewValue};
use tentacle_gpui_kit::components::check;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, t};

use super::FieldSet;
use crate::look;
use tentacle_client::view_values::as_list;

/// L'encre de marque de la pastille d'une prise (« Demandé » de CEF : violet sur violet pâle).
fn brand_ink() -> look::ToneInk {
    let p = theme::palette();
    look::ToneInk {
        strong: p.brand_light,
        fill: p.brand_soft,
        ink: p.brand_light,
    }
}

/// Le multi-choix se dessine-t-il en liste à cocher (un choix au moins porte une aide) ?
pub(super) fn wants_checklist(field: &ViewField) -> bool {
    field.options.iter().any(|option| option.hint.is_some())
}

impl FieldSet {
    pub(super) fn checklist(&mut self, field: &ViewField, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let chosen = as_list(&self.value(&field.key));
        let free: Vec<String> = field
            .options
            .iter()
            .filter(|option| !option.disabled)
            .map(|option| option.value.clone())
            .collect();
        let mut list = div().w_full().flex().flex_col().gap(px(8.0));
        if free.len() >= 3 && !self.disabled {
            let all = free.iter().all(|value| chosen.contains(value));
            let key = field.key.clone();
            let values = free.clone();
            list = list.child(
                div()
                    .id(look::id(&self.scope, &format!("{}-all", field.key)))
                    .px(px(12.0))
                    .py(px(6.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .cursor_pointer()
                    .child(check(all))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.brand_light)
                            .child(t!("extensionViews:selectAllFree", count = free.len())),
                    )
                    .on_click(cx.listener(move |set, _, _, cx| {
                        let mut list = as_list(&set.value(&key));
                        list.retain(|value| !values.contains(value));
                        if !all {
                            list.extend(values.iter().cloned());
                        }
                        set.edit(&key, ViewValue::List(list), cx);
                    })),
            );
        }
        for (index, option) in field.options.iter().enumerate() {
            let on = chosen.contains(&option.value);
            let locked = option.disabled || self.disabled;
            let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(2.0)).child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(option.label.clone()),
            );
            if let (Some(hint), false) = (&option.hint, option.disabled) {
                words = words.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(hint.clone()),
                );
            }
            let mut row = div()
                .id(look::id(&self.scope, &format!("{}-row-{index}", field.key)))
                .w_full()
                .min_h(px(56.0))
                .px(px(12.0))
                .py(px(8.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .rounded(theme::RADIUS_LG)
                .bg(if on { p.accent_soft } else { p.fill_subtle })
                .children(bench::probe(format!("ext.option.{}", option.value)))
                // La case (une place vide pour une prise : les libellés restent alignés).
                .child(
                    div()
                        .size(px(20.0))
                        .flex_none()
                        .when(!option.disabled, |slot| slot.child(check(on))),
                )
                .child(words);
            if option.disabled {
                row = row
                    .opacity(0.8)
                    .children(option.hint.as_ref().map(|hint| look::pill(hint.clone(), brand_ink())));
            }
            if !locked {
                let (key, value) = (field.key.clone(), option.value.clone());
                row = row
                    .cursor_pointer()
                    .hover(move |style| style.bg(if on { p.accent_soft } else { p.fill_soft }))
                    .on_click(cx.listener(move |set, _, _, cx| {
                        let mut list = as_list(&set.value(&key));
                        match list.iter().position(|item| item == &value) {
                            Some(at) => {
                                list.remove(at);
                            }
                            None => list.push(value.clone()),
                        }
                        set.edit(&key, ViewValue::List(list), cx);
                    }));
            }
            list = list.child(row);
        }
        list
    }

    /// Le choix unique à aides : un bouton radio par choix (rond 18, point de l'accent), libellé 14,
    /// l'aide dessous ; un choix `disabled` reste lisible et ne se prend pas.
    pub(super) fn radios(&mut self, field: &ViewField, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let current = super::values::text_of(&self.value(&field.key));
        let mut list = div().w_full().flex().flex_col().gap(px(14.0));
        for (index, option) in field.options.iter().enumerate() {
            let on = option.value == current;
            let ring = div()
                .mt(px(1.0))
                .size(px(18.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .border_2()
                .border_color(if on { p.accent } else { p.text_quaternary })
                .when(on, |ring| {
                    ring.child(div().size(px(8.0)).rounded(theme::RADIUS_PILL).bg(p.accent))
                });
            let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(2.0)).child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_primary)
                    .child(option.label.clone()),
            );
            if let Some(hint) = &option.hint {
                words = words.child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(18.0))
                        .text_color(p.text_tertiary)
                        .child(hint.clone()),
                );
            }
            let mut row = div()
                .id(look::id(&self.scope, &format!("{}-radio-{index}", field.key)))
                .w_full()
                .flex()
                .items_start()
                .gap(px(12.0))
                .children(bench::probe(format!("ext.option.{}", option.value)))
                .child(ring)
                .child(words);
            if option.disabled || self.disabled {
                row = row.opacity(0.45);
            } else {
                let (key, value) = (field.key.clone(), option.value.clone());
                row = row
                    .cursor_pointer()
                    .on_click(cx.listener(move |set, _, _, cx| set.edit(&key, ViewValue::Text(value.clone()), cx)));
            }
            list = list.child(row);
        }
        list
    }
}
