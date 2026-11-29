//! Les CHAMPS d'une vue — pendant exact de `viewFields.ts`. Un secret ne
//! redescend jamais (`secretSet` seulement) ; un bloc de champs se lit tout ou
//! rien.

use std::collections::BTreeSet;

use serde_json::Value;

use super::action::read_call_action;
use super::media::{ReadContext, read_image};
use super::model::ViewValue;
use super::model_fields::{ViewField, ViewFieldKind, ViewOption};
use super::read::{get, read_enum, read_key, read_line, read_list, read_number, record, short_string};

use ViewFieldKind as K;

/// Une barre de filtres : des champs dont la valeur tient dans l'état d'une vue.
pub const FILTER_KINDS: &[ViewFieldKind] = &[K::Search, K::Select, K::Toggle, K::Multiselect, K::Slider, K::Range];
/// Une ligne de liste, une cellule : chaque champ enregistre aussitôt.
pub const LINE_KINDS: &[ViewFieldKind] = &[K::Toggle, K::Select, K::Number, K::Text];
/// Une feuille de confirmation.
pub const CONFIRM_KINDS: &[ViewFieldKind] = &[K::Toggle, K::Select, K::Multiselect, K::Text, K::Number, K::Textarea];

fn read_kind(value: Option<&Value>) -> Option<ViewFieldKind> {
    let names = [
        "text",
        "search",
        "url",
        "secret",
        "number",
        "slider",
        "range",
        "textarea",
        "toggle",
        "select",
        "multiselect",
    ];
    Some(match read_enum(value, &names)? {
        "text" => K::Text,
        "search" => K::Search,
        "url" => K::Url,
        "secret" => K::Secret,
        "number" => K::Number,
        "slider" => K::Slider,
        "range" => K::Range,
        "textarea" => K::Textarea,
        "toggle" => K::Toggle,
        "select" => K::Select,
        _ => K::Multiselect,
    })
}

fn read_option(value: &Value, context: &ReadContext) -> Option<ViewOption> {
    let option = record(Some(value))?;
    let raw = short_string(get(option, "value"), 200)?;
    let label = read_line(get(option, "label"), 60)?;
    Some(ViewOption {
        value: raw.to_owned(),
        label,
        hint: read_line(get(option, "hint"), 120),
        image: read_image(get(option, "image"), context),
        disabled: matches!(get(option, "disabled"), Some(Value::Bool(true))),
    })
}

/// La valeur posée d'un champ, selon sa sorte ; illisible → la valeur vide de la sorte.
fn read_value(kind: ViewFieldKind, raw: Option<&Value>, options: &[ViewOption]) -> ViewValue {
    let text_or_empty = |max| ViewValue::Text(short_string(raw, max).unwrap_or_default().to_owned());
    match kind {
        K::Secret => ViewValue::Null,
        K::Toggle => ViewValue::Bool(matches!(raw, Some(Value::Bool(true)))),
        K::Number | K::Slider => match raw {
            Some(Value::Number(number)) => ViewValue::Number(number.clone()),
            _ => ViewValue::Null,
        },
        K::Range => match raw {
            Some(Value::Array(pair))
                if pair.len() == 2
                    && pair.iter().all(Value::is_number)
                    && pair[0].as_f64().unwrap_or(f64::NAN) <= pair[1].as_f64().unwrap_or(f64::NAN) =>
            {
                ViewValue::Numbers(pair.iter().filter_map(|n| n.as_number().cloned()).collect())
            }
            _ => ViewValue::Numbers(Vec::new()),
        },
        K::Select => match raw.and_then(Value::as_str) {
            Some(text) if options.iter().any(|option| option.value == text) => ViewValue::Text(text.to_owned()),
            _ => ViewValue::Null,
        },
        K::Multiselect => match raw {
            Some(Value::Array(chosen)) => ViewValue::List(
                options
                    .iter()
                    .filter(|option| chosen.iter().any(|item| item.as_str() == Some(option.value.as_str())))
                    .map(|option| option.value.clone())
                    .collect(),
            ),
            _ => ViewValue::List(Vec::new()),
        },
        K::Textarea => text_or_empty(4000),
        _ => text_or_empty(500),
    }
}

/// Un champ, ou rien. `inline` : un champ de ligne ou de cellule, qui doit enregistrer par `change`.
pub fn read_field(value: &Value, context: &ReadContext, inline: bool) -> Option<ViewField> {
    let raw = record(Some(value))?;
    let (key, kind, label) = (
        read_key(get(raw, "key")),
        read_kind(get(raw, "kind")),
        read_line(get(raw, "label"), 60),
    );
    let (key, kind, label) = (key?, kind?, label?);
    let choice = matches!(kind, K::Select | K::Multiselect);
    let options = if choice {
        read_list(get(raw, "options"), 50, |raw| read_option(raw, context))
    } else {
        Vec::new()
    };
    if choice && options.is_empty() {
        return None;
    }
    let numeric = matches!(kind, K::Number | K::Slider | K::Range);
    let number = |name| if numeric { read_number(get(raw, name)) } else { None };
    let (min, max) = (number("min"), number("max"));
    if matches!(kind, K::Slider | K::Range) && !matches!((min, max), (Some(min), Some(max)) if min < max) {
        return None;
    }
    let change = record(get(raw, "change")).and_then(|change| read_call_action(Some(change), context));
    if inline && change.is_none() {
        return None;
    }
    let typed = matches!(kind, K::Search | K::Text);
    let debounce =
        read_number(get(raw, "debounceMs")).filter(|ms| typed && ms.fract() == 0.0 && (0.0..=2000.0).contains(ms));
    Some(ViewField {
        value: read_value(kind, get(raw, "value"), &options),
        secret_set: kind == K::Secret && matches!(get(raw, "secretSet"), Some(Value::Bool(true))),
        hint: read_line(get(raw, "hint"), 300),
        placeholder: read_line(get(raw, "placeholder"), 120),
        required: matches!(get(raw, "required"), Some(Value::Bool(true))),
        step: number("step"),
        debounce_ms: debounce.map(|ms| ms as u32),
        change: if inline { change.map(Box::new) } else { None },
        key,
        kind,
        label,
        options,
        min,
        max,
    })
}

/// Les champs d'un bloc — TOUT OU RIEN : un illisible, une clé en double, une sorte interdite → aucun.
pub fn read_fields_all(
    value: Option<&Value>,
    max: usize,
    allowed: Option<&[ViewFieldKind]>,
    context: &ReadContext,
    inline: bool,
) -> Option<Vec<ViewField>> {
    let Some(Value::Array(items)) = value else { return None };
    if items.is_empty() || items.len() > max {
        return None;
    }
    let mut keys = BTreeSet::new();
    let mut fields = Vec::new();
    for raw in items {
        let field = read_field(raw, context, inline)?;
        if !keys.insert(field.key.clone()) || allowed.is_some_and(|allowed| !allowed.contains(&field.kind)) {
            return None;
        }
        fields.push(field);
    }
    Some(fields)
}
