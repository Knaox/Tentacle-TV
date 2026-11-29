//! Lecture prudente d'un JSON venu du serveur.
//!
//! Portage de `core/json.ts` (offline-core). Les DTO de Jellyfin ne sont pas
//! notre schéma : ils changent de version en version, et un champ manquant ne
//! doit jamais faire tomber une photo de fiche. Rien ici n'échoue : ce qui
//! n'est pas du JSON vaut `null` (`JsValue::Null`, comme dans le TypeScript,
//! où un JSON illisible et un `null` écrit ne se distinguent pas), et ce qui
//! n'a pas la forme attendue vaut `None`.

use crate::offline::rules::js_json::{JsObject, JsValue, js_json_parse};

/// Octets UTF-8 → texte, comme le `TextDecoder` dont `decodeUtf8` se sert :
/// U+FFFD sur une séquence invalide, et la marque d'ordre d'octets de tête
/// retirée (une seule).
pub fn decode_utf8(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix('\u{FEFF}').unwrap_or(&text).to_owned()
}

/// Analyse des octets UTF-8 ; `null` si ce n'est pas du JSON.
pub fn parse_json(bytes: &[u8]) -> JsValue {
    parse_json_text(&decode_utf8(bytes))
}

/// Analyse un texte ; `null` si ce n'est pas du JSON.
pub fn parse_json_text(text: &str) -> JsValue {
    js_json_parse(text).unwrap_or(JsValue::Null)
}

/// L'objet, ou rien. Un tableau n'en est pas un — c'est voulu.
pub fn as_record(value: &JsValue) -> Option<&JsObject> {
    value.as_object()
}

/// Le tableau, ou rien.
pub fn as_array(value: &JsValue) -> Option<&[JsValue]> {
    value.as_array()
}

/// L'entier, ou rien. Les DTO rendent parfois un flottant là où on attend un
/// entier : il est tronqué vers zéro (`Math.trunc`). Un nombre de JavaScript :
/// `1e21` reste `1e21`.
pub fn as_integer(value: &JsValue) -> Option<f64> {
    value.as_number().filter(|number| number.is_finite()).map(f64::trunc)
}

/// La chaîne non vide, ou rien.
pub fn as_string(value: &JsValue) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

/// Champ d'un objet, en une étape ; rien si ce n'est pas un objet ou si le
/// champ n'y est pas (`undefined`).
pub fn field<'a>(value: &'a JsValue, key: &str) -> Option<&'a JsValue> {
    as_record(value).and_then(|record| record.get(key))
}
