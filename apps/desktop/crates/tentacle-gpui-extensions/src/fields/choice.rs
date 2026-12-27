//! Les champs à CHOIX et à CURSEUR : le multi-choix en puces (logo, libellé, aide en infobulle, un
//! choix désactivé reste lisible et ne se prend pas), le curseur et la plage `[bas, haut]`.
use gpui::{AnyElement, Context, Div, ElementId, Window, div, prelude::*, px};
use tentacle_client::{ViewField, ViewOption, ViewValue};
use tentacle_gpui_kit::components::{self, Range, Select};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon};

use super::{FieldLayout, FieldSet};
use crate::{look, media};
use tentacle_client::view_values::{as_f64, as_list, as_range, number_value, range_value, shown_number, text_of};

/// Le libellé d'un choix dans un sélecteur : son aide entre parenthèses quand il est désactivé.
pub(super) fn option_label(option: &ViewOption) -> String {
    match (&option.hint, option.disabled) {
        (Some(hint), true) => format!("{} ({hint})", option.label),
        _ => option.label.clone(),
    }
}

impl FieldSet {
    /// Le sélecteur ; en rangée d'outils, la PASTILLE de CEF. Le tri (clé d'état `sort`, le nom que le
    /// contrat donne au tri) y porte l'icône ↓↑ de CEF (`SortIcon` du catalogue).
    pub(super) fn select(
        &mut self,
        field: &ViewField,
        id: ElementId,
        value: &ViewValue,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut select = Select::new(id, text_of(value)).disabled(self.disabled);
        if matches!(self.layout, FieldLayout::Toolbar | FieldLayout::Row) {
            select = select.pill();
            if field.key == "sort" {
                select = select.icon(Icon::SortGlyph);
            }
        }
        for option in &field.options {
            select = select.option(option.value.clone(), option_label(option));
        }
        let (options, key, me) = (field.options.clone(), field.key.clone(), cx.weak_entity());
        select
            .on_select(move |chosen, _, cx| {
                // Un choix désactivé (« déjà dans la bibliothèque ») ne se prend pas.
                if options.iter().any(|option| option.value == chosen && option.disabled) {
                    return;
                }
                let _ = me.update(cx, |set, cx| set.edit(&key, ViewValue::Text(chosen.to_owned()), cx));
            })
            .into_any_element()
    }

    /// Le multi-choix : une puce par choix, celle qui est prise à l'accent.
    pub(super) fn chips(&mut self, field: &ViewField, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let chosen = as_list(&self.value(&field.key));
        let mut row = div().w_full().flex().flex_wrap().gap(px(8.0));
        let long = self.long_choice(field, &chosen, window, cx);
        for index in long.shown {
            let option = &field.options[index];
            let on = chosen.contains(&option.value);
            let option_key = format!("{}-opt-{index}", field.key);
            let mut chip = div()
                .id(look::id(&self.scope, &option_key))
                .h(px(34.0))
                .pl(px(if option.image.is_some() { 6.0 } else { 14.0 }))
                .pr(px(14.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .font_weight(if on { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM });
            if let Some(image) = &option.image {
                chip = chip.child(
                    div()
                        .flex_none()
                        .size(px(22.0))
                        .rounded(px(6.0))
                        .overflow_hidden()
                        .child(
                            media::image_box(
                                look::id(&self.scope, &format!("{option_key}-logo")),
                                image,
                                gpui::size(px(22.0), px(22.0)),
                                cx,
                            )
                            .rounded(px(6.0)),
                        ),
                );
            }
            chip = chip.child(option.label.clone());
            if on {
                chip = chip
                    .bg(p.accent_soft)
                    .text_color(p.text_primary)
                    .child(icon(Icon::Check, px(14.0), p.accent));
            } else {
                chip = chip.bg(p.fill_subtle).text_color(p.text_secondary);
            }
            if let Some(hint) = &option.hint {
                chip = chip.tooltip(components::tip(hint.clone()));
            }
            if option.disabled || self.disabled {
                chip = chip.opacity(0.45);
            } else {
                let (key, value) = (field.key.clone(), option.value.clone());
                chip = chip
                    .cursor_pointer()
                    .hover(move |style| {
                        style
                            .bg(if on { p.accent_soft } else { p.fill_soft })
                            .text_color(p.text_primary)
                    })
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
            row = row.child(chip);
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(long.search)
            .child(row)
            .children(long.after)
    }

    /// Les bornes d'un curseur (le lecteur du contrat les exige pour `slider` et `range`).
    fn bounds(field: &ViewField) -> (f64, f64, f64) {
        let min = field.min.unwrap_or(0.0);
        let max = field.max.unwrap_or(min + 1.0).max(min);
        (min, max, field.step.filter(|step| *step > 0.0).unwrap_or(1.0))
    }

    fn shown(value: String) -> Div {
        let p = theme::palette();
        div()
            .flex_none()
            .min_w(px(44.0))
            .text_size(px(13.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .child(value)
    }

    /// Le curseur : la piste du kit, la valeur écrite à droite.
    pub(super) fn slider(&mut self, field: &ViewField, cx: &mut Context<Self>) -> Div {
        let (min, max, step) = Self::bounds(field);
        let value = as_f64(&self.value(&field.key)).unwrap_or(min).clamp(min, max);
        let (me, key) = (cx.weak_entity(), field.key.clone());
        #[allow(clippy::cast_possible_truncation)]
        let track = Range::new(
            look::id(&self.scope, &field.key),
            value as f32,
            (min as f32)..=(max as f32),
        )
        .step(step as f32)
        .on_change(move |next, _, cx| {
            let _ = me.update(cx, |set, cx| {
                set.edit(&key, number_value(snap(f64::from(next), step)), cx)
            });
        });
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(div().flex_1().min_w_0().child(track))
            .child(Self::shown(shown_number(value)))
    }

    /// La plage : deux curseurs (le bas, le haut) qui ne se croisent pas, « bas – haut » à droite.
    pub(super) fn range(&mut self, field: &ViewField, cx: &mut Context<Self>) -> Div {
        let (min, max, step) = Self::bounds(field);
        let (low, high) = as_range(&self.value(&field.key), min, max);
        let track = |end: &'static str, value: f64, cx: &mut Context<Self>| {
            let (me, key) = (cx.weak_entity(), field.key.clone());
            #[allow(clippy::cast_possible_truncation)]
            let range = Range::new(
                look::id(&self.scope, &format!("{}-{end}", field.key)),
                value as f32,
                (min as f32)..=(max as f32),
            );
            #[allow(clippy::cast_possible_truncation)]
            range.step(step as f32).on_change(move |next, _, cx| {
                let next = snap(f64::from(next), step);
                let _ = me.update(cx, |set, cx| {
                    let (low, high) = as_range(&set.value(&key), min, max);
                    let value = if end == "low" {
                        range_value(next.min(high), high)
                    } else {
                        range_value(low, next.max(low))
                    };
                    set.edit(&key, value, cx);
                });
            })
        };
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(div().flex_1().min_w_0().child(track("low", low, cx)))
            .child(div().flex_1().min_w_0().child(track("high", high, cx)))
            .child(Self::shown(format!("{} – {}", shown_number(low), shown_number(high))))
    }
}

/// Cale une valeur du curseur sur le pas (le curseur du kit rend un flottant simple).
fn snap(value: f64, step: f64) -> f64 {
    let snapped = (value / step).round() * step;
    // Six décimales : assez pour 0,1 et 0,5, sans la poussière du flottant simple.
    (snapped * 1e6).round() / 1e6
}

#[cfg(test)]
mod tests {
    use super::snap;

    #[test]
    fn a_slider_value_lands_on_its_step_without_float_dust() {
        assert_eq!(snap(6.499_999_8, 0.5), 6.5);
        assert_eq!(snap(0.300_000_01, 0.1), 0.3);
        assert_eq!(snap(1989.6, 1.0), 1990.0);
    }
}
