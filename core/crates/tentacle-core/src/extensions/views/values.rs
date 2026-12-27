//! Les VALEURS d'un champ, lues et écrites sans rien croire : un texte, un nombre, un interrupteur,
//! une liste de choix, une plage `[bas, haut]`.

use super::model::ViewValue;
use super::model_fields::{ViewField, ViewFieldKind};

/// Le texte d'une valeur dans un champ de saisie.
pub fn text_of(value: &ViewValue) -> String {
    match value {
        ViewValue::Text(text) => text.clone(),
        ViewValue::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

/// Un nombre du contrat (les entiers restent des entiers : « 5 », jamais « 5.0 »).
pub fn number_value(value: f64) -> ViewValue {
    if value.fract() == 0.0 && value.abs() < 9.0e15 {
        // Entier exact : la conversion ne perd rien dans cette borne.
        #[allow(clippy::cast_possible_truncation)]
        return ViewValue::Number(serde_json::Number::from(value as i64));
    }
    serde_json::Number::from_f64(value).map_or(ViewValue::Null, ViewValue::Number)
}

/// La valeur d'un champ numérique saisi : un nombre, sinon rien.
pub fn typed_number(text: &str) -> ViewValue {
    let text = text.trim().replace(',', ".");
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => number_value(value),
        _ => ViewValue::Null,
    }
}

pub fn as_f64(value: &ViewValue) -> Option<f64> {
    match value {
        ViewValue::Number(number) => number.as_f64(),
        ViewValue::Text(text) => text.trim().parse().ok(),
        _ => None,
    }
}

pub fn as_bool(value: &ViewValue) -> bool {
    match value {
        ViewValue::Bool(on) => *on,
        ViewValue::Text(text) => text == "1" || text == "true",
        ViewValue::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        _ => false,
    }
}

/// Les choix d'un multi-choix (une liste, ou un texte joint par des virgules : l'état d'une vue).
pub fn as_list(value: &ViewValue) -> Vec<String> {
    match value {
        ViewValue::List(items) => items.clone(),
        ViewValue::Text(text) => text
            .split(',')
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

/// Les deux bornes d'une plage, rangées et gardées dans `[min, max]`.
pub fn as_range(value: &ViewValue, min: f64, max: f64) -> (f64, f64) {
    let numbers: Vec<f64> = match value {
        ViewValue::Numbers(numbers) => numbers.iter().filter_map(serde_json::Number::as_f64).collect(),
        ViewValue::List(items) => items.iter().filter_map(|item| item.trim().parse().ok()).collect(),
        ViewValue::Text(text) => text.split(',').filter_map(|item| item.trim().parse().ok()).collect(),
        _ => Vec::new(),
    };
    let low = numbers.first().copied().unwrap_or(min).clamp(min, max);
    let high = numbers.get(1).copied().unwrap_or(max).clamp(min, max);
    (low.min(high), low.max(high))
}

pub fn range_value(low: f64, high: f64) -> ViewValue {
    let number = |value: f64| match number_value(value) {
        ViewValue::Number(number) => number,
        _ => serde_json::Number::from(0),
    };
    ViewValue::Numbers(vec![number(low), number(high)])
}

/// Rien de saisi ? (Un interrupteur éteint n'est pas « vide » : il a une valeur.)
pub fn is_empty(value: &ViewValue) -> bool {
    match value {
        ViewValue::Null => true,
        ViewValue::Text(text) => text.trim().is_empty(),
        ViewValue::List(items) => items.is_empty(),
        ViewValue::Numbers(numbers) => numbers.is_empty(),
        ViewValue::Bool(_) | ViewValue::Number(_) => false,
    }
}

/// Un filtre est-il POSÉ ? Une valeur non vide, et autre que le REPOS du champ : le premier choix
/// d'un sélecteur (« Popularité », « Tous »), un interrupteur éteint, une plage entière.
pub fn is_posed(field: &ViewField, value: &ViewValue) -> bool {
    if is_empty(value) {
        return false;
    }
    match field.kind {
        ViewFieldKind::Select => field.options.first().is_none_or(|first| text_of(value) != first.value),
        ViewFieldKind::Toggle => as_bool(value),
        ViewFieldKind::Range => {
            let min = field.min.unwrap_or(0.0);
            let max = field.max.unwrap_or(min + 1.0).max(min);
            as_range(value, min, max) != (min, max)
        }
        _ => true,
    }
}

/// Un nombre montré à l'utilisateur (« 6,5 » en français s'écrit par l'extension : ici le point).
pub fn shown_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_stay_whole_on_the_wire() {
        assert_eq!(serde_json::to_string(&number_value(5.0)).unwrap(), "5");
        assert_eq!(serde_json::to_string(&number_value(6.5)).unwrap(), "6.5");
        assert_eq!(typed_number(" 12 "), number_value(12.0));
        assert_eq!(typed_number("6,5"), number_value(6.5));
        assert_eq!(typed_number("abc"), ViewValue::Null);
    }

    #[test]
    fn a_range_is_ordered_and_kept_within_its_bounds() {
        let value = ViewValue::Numbers(vec![2020.into(), 1990.into()]);
        assert_eq!(as_range(&value, 1900.0, 2030.0), (1990.0, 2020.0));
        assert_eq!(as_range(&ViewValue::Null, 0.0, 10.0), (0.0, 10.0));
        assert_eq!(as_range(&ViewValue::Text("3,99".into()), 0.0, 10.0), (3.0, 10.0));
        assert_eq!(
            serde_json::to_string(&range_value(1990.0, 2020.0)).unwrap(),
            "[1990,2020]"
        );
    }

    #[test]
    fn a_state_text_reads_back_as_choices_and_switches() {
        assert_eq!(as_list(&ViewValue::Text("8,337".into())), vec!["8", "337"]);
        assert!(as_list(&ViewValue::Text(String::new())).is_empty());
        assert!(as_bool(&ViewValue::Text("1".into())));
        assert!(!as_bool(&ViewValue::Text(String::new())));
        assert!(is_empty(&ViewValue::Text("  ".into())));
        assert!(!is_empty(&ViewValue::Bool(false)));
        assert_eq!(shown_number(6.5), "6.5");
        assert_eq!(shown_number(7.0), "7");
    }
}
