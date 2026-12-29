//! CE QUI PART D'UN FORMULAIRE de vue, et ce qui y manque : un nombre tapé devient un nombre (« 6,5 » vaut 6,5 ; autre chose,
//! rien), un secret laissé vide ne part pas, une réponse obligatoire se réclame — sauf un secret déjà enregistré.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Number;
use ts_rs::TS;

use crate::extensions::views::{ViewField, ViewFieldKind, ViewValue};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewForm")]
pub struct ViewForm {
    /// Ce que l'envoi emporte.
    pub values: BTreeMap<String, ViewValue>,
    /// Les champs obligatoires encore vides ; aucun : on peut envoyer.
    pub missing: Vec<String>,
}

fn is_blank(value: &ViewValue) -> bool {
    match value {
        ViewValue::Null => true,
        ViewValue::Text(text) => text.trim().is_empty(),
        ViewValue::List(items) => items.is_empty(),
        ViewValue::Numbers(items) => items.is_empty(),
        ViewValue::Bool(_) | ViewValue::Number(_) => false,
    }
}

/// Un nombre entier s'écrit sans virgule (`12`, jamais `12.0`) : l'extension lit ce que JavaScript aurait écrit.
fn written(number: f64) -> Option<Number> {
    const EXACT: f64 = 9_007_199_254_740_991.0;
    if number.fract() == 0.0 && number.abs() <= EXACT {
        return Some(Number::from(number as i64));
    }
    Number::from_f64(number)
}

fn number_of(value: &ViewValue) -> ViewValue {
    match value {
        ViewValue::Number(_) => value.clone(),
        ViewValue::Text(text) => {
            let text = text.trim().replacen(',', ".", 1);
            // `parse` accepte « inf » et « nan » : un champ de nombre, non.
            let digits = !text.is_empty()
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || b"+-.eE".contains(&byte));
            let read = digits.then(|| text.parse::<f64>().ok()).flatten();
            read.filter(|read| read.is_finite())
                .and_then(written)
                .map_or(ViewValue::Null, ViewValue::Number)
        }
        _ => ViewValue::Null,
    }
}

/// `edited` : ce que l'utilisateur a changé, le reste vaut ce que la vue en dit.
pub fn form_of(fields: &[ViewField], edited: &BTreeMap<String, ViewValue>) -> ViewForm {
    let mut form = ViewForm {
        values: BTreeMap::new(),
        missing: Vec::new(),
    };
    for field in fields {
        let value = edited.get(&field.key).unwrap_or(&field.value);
        let blank = is_blank(value);
        if field.required && blank && !field.secret_set && field.kind != ViewFieldKind::Toggle {
            form.missing.push(field.key.clone());
        }
        if field.kind == ViewFieldKind::Secret && blank {
            continue;
        }
        let sent = if field.kind == ViewFieldKind::Number {
            number_of(value)
        } else {
            value.clone()
        };
        form.values.insert(field.key.clone(), sent);
    }
    form
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn field(kind: &str, key: &str, more: serde_json::Value) -> ViewField {
        let mut raw = json!({ "key": key, "kind": kind, "label": key, "hint": null, "placeholder": null, "required": false,
            "value": null, "secretSet": false, "options": [], "min": null, "max": null, "step": null, "debounceMs": null, "change": null });
        for (name, value) in more.as_object().into_iter().flatten() {
            raw[name] = value.clone();
        }
        serde_json::from_value(raw).unwrap()
    }

    fn sent(fields: &[ViewField], edited: serde_json::Value) -> (serde_json::Value, Vec<String>) {
        let form = form_of(fields, &serde_json::from_value(edited).unwrap());
        (serde_json::to_value(form.values).unwrap(), form.missing)
    }

    #[test]
    fn a_typed_number_leaves_as_a_number_and_a_blank_secret_stays() {
        let fields = [
            field("number", "n", json!({})),
            field("secret", "key", json!({ "secretSet": true })),
            field("text", "name", json!({ "value": "Pain" })),
        ];
        assert_eq!(
            sent(&fields, json!({ "n": "4,5" })).0,
            json!({ "n": 4.5, "name": "Pain" })
        );
        assert_eq!(
            sent(&fields, json!({ "n": " 12 " })).0.to_string(),
            r#"{"n":12,"name":"Pain"}"#
        );
        for typed in ["abc", "", "inf", "NaN", "1,2,3"] {
            assert_eq!(sent(&fields, json!({ "n": typed })).0["n"], json!(null), "{typed}");
        }
        assert_eq!(sent(&fields, json!({ "key": "s3" })).0["key"], "s3");
    }

    #[test]
    fn a_required_answer_is_claimed_unless_a_secret_is_already_there() {
        let required = |more: serde_json::Value| {
            let mut more = more;
            more["required"] = json!(true);
            more
        };
        let text = [field("text", "a", required(json!({})))];
        assert_eq!(sent(&text, json!({ "a": "  " })).1, ["a"]);
        assert!(sent(&text, json!({ "a": "x" })).1.is_empty());
        assert!(
            sent(
                &[field("secret", "k", required(json!({ "secretSet": true })))],
                json!({})
            )
            .1
            .is_empty()
        );
        assert!(
            sent(&[field("toggle", "t", required(json!({})))], json!({}))
                .1
                .is_empty()
        );
        assert_eq!(
            sent(
                &[field("multiselect", "m", required(json!({ "value": [] })))],
                json!({})
            )
            .1,
            ["m"]
        );
    }
}
