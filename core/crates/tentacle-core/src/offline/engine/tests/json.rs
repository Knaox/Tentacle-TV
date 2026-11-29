//! La lecture prudente d'un JSON (`json.ts`) : la parité, et la règle en mots.

use serde::Deserialize;

use crate::offline::engine::json::{
    as_array, as_integer, as_record, as_string, decode_utf8, field, parse_json, parse_json_text,
};
use crate::offline::rules::js_json::{JsValue, js_json_stringify};
use crate::parity;

#[derive(Deserialize)]
struct Input {
    text: Option<String>,
    bytes: Option<Vec<u8>>,
    key: String,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Shape {
    json: Option<String>,
    record: bool,
    array_length: Option<usize>,
    integer: Option<f64>,
    string: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Expected {
    value: Shape,
    field: Option<Shape>,
}

fn shape(value: &JsValue) -> Shape {
    Shape {
        json: Some(js_json_stringify(value)),
        record: as_record(value).is_some(),
        array_length: as_array(value).map(<[JsValue]>::len),
        integer: as_integer(value),
        string: as_string(value).map(str::to_owned),
    }
}

#[test]
fn the_careful_reading_is_that_of_typescript() {
    let cases = parity::load::<Input, Expected>("offline/engine.json.cases.json");
    assert!(cases.len() >= 100, "le jeu de cas communs est trop mince");
    for case in cases {
        let parsed = match (&case.input.bytes, &case.input.text) {
            (Some(bytes), _) => parse_json(bytes),
            (None, text) => parse_json_text(text.as_deref().unwrap_or("")),
        };
        let actual = Expected {
            value: shape(&parsed),
            field: field(&parsed, &case.input.key).map(shape),
        };
        assert_eq!(actual, case.expected, "{}", case.name);
    }
}

#[test]
fn what_is_not_json_is_null_and_never_an_error() {
    for text in ["", "{oops", "[1,]", "undefined", "\u{FEFF}{}"] {
        assert_eq!(parse_json_text(text), JsValue::Null, "{text}");
    }
    assert_eq!(parse_json(b""), JsValue::Null);
    // Les octets, eux, perdent leur marque d'ordre de tête — une seule.
    assert!(as_record(&parse_json(b"\xEF\xBB\xBF{}")).is_some());
    assert_eq!(parse_json(b"\xEF\xBB\xBF\xEF\xBB\xBF{}"), JsValue::Null);
    assert_eq!(decode_utf8(b"a\xFFb"), "a\u{FFFD}b");
}

#[test]
fn each_reader_gives_the_value_or_nothing() {
    let dto = parse_json_text(r#"{"Index":3.9,"Neg":-0.5,"Name":"Un film","Empty":"","List":[1],"Big":1e21}"#);
    // Un tableau n'est pas un objet, et un objet n'est pas un tableau.
    assert!(as_record(&dto).is_some() && as_array(&dto).is_none());
    let list = field(&dto, "List").expect("le champ");
    assert!(as_record(list).is_none() && as_array(list).is_some_and(|items| items.len() == 1));
    // Un flottant là où on attend un entier : tronqué vers zéro.
    assert_eq!(field(&dto, "Index").and_then(as_integer), Some(3.0));
    assert_eq!(field(&dto, "Neg").and_then(as_integer), Some(0.0));
    assert_eq!(field(&dto, "Big").and_then(as_integer), Some(1e21));
    assert_eq!(field(&dto, "Name").and_then(as_integer), None);
    // La chaîne vide ne vaut rien.
    assert_eq!(field(&dto, "Name").and_then(as_string), Some("Un film"));
    assert_eq!(field(&dto, "Empty").and_then(as_string), None);
    assert_eq!(field(&dto, "Index").and_then(as_string), None);
    // Un champ absent, ou demandé à ce qui n'est pas un objet.
    assert!(field(&dto, "Absent").is_none() && field(list, "0").is_none());
    assert!(field(&JsValue::Null, "a").is_none());
}
