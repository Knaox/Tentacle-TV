//! Un seuil « avant la fin » (`BeforeEndTargetFields.tsx`) : son unité, puis sa valeur — la même
//! paire pour le seuil par défaut et pour chaque règle. Les deux unités ne se convertissent pas
//! l'une dans l'autre : changer d'unité repart d'une valeur usuelle de cette unité-là.
use std::rc::Rc;

use gpui::{App, ParentElement, SharedString, Styled, div, px};
use serde_json::Value;
use tentacle_client::{
    NEXT_BEFORE_END_PERCENT_MAX, NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_SECONDS_MAX, NEXT_BEFORE_END_SECONDS_MIN,
};
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::{t, theme};

use super::segmented::{Segment, segmented};
use super::setting_parts::leak_probe;

/// Écrire un seuil : (unité, valeur).
pub(super) type WriteTarget = Rc<dyn Fn(&'static str, f64, &mut App)>;

/// La valeur usuelle de chaque unité, posée au changement d'unité (pas de conversion : 98 % ne
/// vaut aucun nombre de secondes en particulier).
fn usual(mode: &str) -> f64 {
    if mode == "seconds" { 30.0 } else { 98.0 }
}

/// (min, max, pas) d'une unité.
fn bounds(mode: &str) -> (f64, f64, f64) {
    if mode == "seconds" {
        (NEXT_BEFORE_END_SECONDS_MIN, NEXT_BEFORE_END_SECONDS_MAX, 5.0)
    } else {
        (NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_PERCENT_MAX, 1.0)
    }
}

/// Les règles, celle d'`index` remplacée.
pub(super) fn replace_rule(rules: &[Value], index: usize, next: Value) -> Value {
    let mut all = rules.to_vec();
    if let Some(slot) = all.get_mut(index) {
        *slot = next;
    }
    Value::Array(all)
}

fn mode_of(target: &Value) -> &'static str {
    if target["mode"].as_str() == Some("seconds") {
        "seconds"
    } else {
        "percent"
    }
}

/// L'unité, puis la valeur (`BeforeEndTargetFields`) : la même paire pour le seuil global et
/// chaque règle.
pub(super) fn target_fields(key: &str, target: &Value, write: WriteTarget) -> gpui::Div {
    let p = theme::palette();
    let mode = mode_of(target);
    let (min, max, step) = bounds(mode);
    let value = target["value"].as_f64().unwrap_or_else(|| usual(mode)).clamp(min, max);
    let unit_write = write.clone();
    let unit = segmented(
        leak_probe("beforeEnd", &format!("{key}.mode")),
        mode,
        vec![
            Segment {
                id: "percent",
                label: t!("preferences:beforeEndModePercent").into(),
            },
            Segment {
                id: "seconds",
                label: t!("preferences:beforeEndModeSeconds").into(),
            },
        ],
        move |id: &'static str| -> super::group::Click {
            let write = unit_write.clone();
            Box::new(move |_, _, cx| {
                if id != mode {
                    write(id, usual(id), cx);
                }
            })
        },
    );
    let range = Range::new(
        SharedString::from(format!("settings.beforeEnd.{key}.value")),
        value as f32,
        min as f32..=max as f32,
    )
    .step(step as f32)
    .on_change(move |next, _, cx| write(mode, f64::from(next), cx));
    let (label, shown) = if mode == "percent" {
        ("beforeEndPercentLabel", "beforeEndPercentValue")
    } else {
        ("beforeEndSecondsLabel", "beforeEndSecondsValue")
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(div().flex().child(unit))
        .child(
            div()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap(px(16.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(p.text_tertiary)
                                .child(t!(&format!("preferences:{label}"))),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(p.text_secondary)
                                .child(t!(&format!("preferences:{shown}"), value = value as i64)),
                        ),
                )
                .child(div().mt(px(8.0)).max_w(px(384.0)).child(range)),
        )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{bounds, mode_of, replace_rule, usual};

    #[test]
    fn a_unit_starts_from_its_usual_value_within_the_engine_bounds() {
        assert_eq!(usual("percent"), 98.0);
        assert_eq!(usual("seconds"), 30.0);
        let (min, max, step) = bounds("seconds");
        assert!((min..=max).contains(&usual("seconds")) && step == 5.0);
        let (min, max, step) = bounds("percent");
        assert!((min..=max).contains(&usual("percent")) && step == 1.0);
        assert_eq!(mode_of(&json!({ "mode": "seconds" })), "seconds");
        assert_eq!(mode_of(&json!({})), "percent");
    }

    #[test]
    fn a_rule_is_replaced_in_place() {
        let rules = vec![json!({ "value": 1 }), json!({ "value": 2 })];
        assert_eq!(
            replace_rule(&rules, 1, json!({ "value": 3 })),
            json!([{ "value": 1 }, { "value": 3 }])
        );
        assert_eq!(
            replace_rule(&rules, 5, json!({})),
            json!([{ "value": 1 }, { "value": 2 }])
        );
    }
}
