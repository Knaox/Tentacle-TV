//! Les rappels qu'un compte peut masquer « pour de bon » — et le contrat de
//! `GET/PUT /api/preferences/hints`. Pendant de `help/dismissibleHints.ts`
//! (shared, recopié octet pour octet dans le backend).
//!
//! Une préférence du COMPTE, pas de l'appareil. ⚠️ Ces noms traversent le
//! réseau et la base : ils ne se renomment jamais.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

/// Liste FERMÉE, dans l'ordre du contrat : le serveur refuse tout autre nom.
pub const DISMISSIBLE_HINTS: [&str; 11] = [
    "trailerHelp",
    "serverUpdate",
    "tmdbKey",
    "adminPublicUrl",
    "adminDirectPlay",
    "adminTmdbKey",
    "adminJellyfin",
    "autoQuality",
    "adminSegmentPlugins",
    "adminRemoveMariadb",
    "familyPin",
];

/// Ce que savait retenir un serveur d'avant la liste `known`.
pub const LEGACY_KNOWN_HINTS: [&str; 1] = ["trailerHelp"];

/// Une marque est une version (« 1.23.0 ») : courte, sans espace.
pub const HINT_MARK_MAX_LENGTH: usize = 32;

/// Le nom tel que le contrat le porte (durée `'static`), s'il existe.
pub fn known_hint(name: &str) -> Option<&'static str> {
    DISMISSIBLE_HINTS.into_iter().find(|hint| *hint == name)
}

pub fn is_dismissible_hint(value: &Value) -> bool {
    value.as_str().is_some_and(|name| known_hint(name).is_some())
}

/// `/^[\w.+-]+$/`, entre 1 et 32 unités UTF-16 (tout y est ASCII).
fn is_hint_mark_text(mark: &str) -> bool {
    !mark.is_empty()
        && mark.encode_utf16().count() <= HINT_MARK_MAX_LENGTH
        && mark
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.+-".contains(&byte))
}

pub fn is_hint_mark(value: &Value) -> bool {
    value.as_str().is_some_and(is_hint_mark_text)
}

/// Le nom d'une entrée rangée : l'entrée elle-même, ou son champ `hint`.
fn entry_name(entry: &Value) -> Option<&Value> {
    match entry {
        Value::Object(fields) => fields.get("hint"),
        // `typeof [] === "object"` : une liste n'a pas de champ `hint`.
        Value::Array(_) => None,
        other => Some(other),
    }
}

/// La liste lue en base, nettoyée : les seuls noms connus, chacun une fois,
/// dans l'ordre du contrat. Une valeur illisible vaut « rien de masqué ».
pub fn normalize_dismissed_hints(raw: &Value) -> Vec<&'static str> {
    let names: Vec<&Value> = raw.as_array().into_iter().flatten().filter_map(entry_name).collect();
    let listed = |hint: &str| names.iter().any(|name| name.as_str() == Some(hint));
    DISMISSIBLE_HINTS.into_iter().filter(|hint| listed(hint)).collect()
}

/// Une marque retenue : le rappel, et la version qu'il retient.
fn mark_of<'a>(hint: Option<&Value>, mark: Option<&'a Value>) -> Option<(&'static str, &'a str)> {
    let hint = hint.and_then(Value::as_str).and_then(known_hint)?;
    let mark = mark.and_then(Value::as_str).filter(|mark| is_hint_mark_text(mark))?;
    Some((hint, mark))
}

/// Les marques d'une liste lue en base (entrées `{ hint, mark }`) ou d'une
/// réponse (objet `marks`). Une marque illisible est ignorée ; la dernière
/// d'un même rappel l'emporte. L'ordre rendu n'a pas de sens : c'est un objet
/// (⚠️ le JSON du cœur range les clés d'un objet par ordre alphabétique, pas
/// dans l'ordre d'insertion de JavaScript).
pub fn normalize_hint_marks(raw: &Value) -> Vec<(&'static str, String)> {
    let mut marks: Vec<(&'static str, String)> = Vec::new();
    let mut keep = |hint: &'static str, mark: &str| match marks.iter_mut().find(|(known, _)| *known == hint) {
        Some(entry) => mark.clone_into(&mut entry.1),
        None => marks.push((hint, mark.to_owned())),
    };
    match raw {
        Value::Array(entries) => {
            for fields in entries.iter().filter_map(Value::as_object) {
                if let Some((hint, mark)) = mark_of(fields.get("hint"), fields.get("mark")) {
                    keep(hint, mark);
                }
            }
        }
        Value::Object(fields) => {
            for (hint, mark) in fields {
                if let Some((hint, mark)) = mark_of(Some(&Value::String(hint.clone())), Some(mark)) {
                    keep(hint, mark);
                }
            }
        }
        _ => {}
    }
    marks
}

/// La liste fermée annoncée par un serveur ; `LEGACY_KNOWN_HINTS` s'il n'en annonce pas.
pub fn normalize_known_hints(raw: &Value) -> Vec<&'static str> {
    let Some(listed) = raw.as_array() else {
        return LEGACY_KNOWN_HINTS.to_vec();
    };
    DISMISSIBLE_HINTS
        .into_iter()
        .filter(|hint| listed.iter().any(|entry| entry.as_str() == Some(hint)))
        .collect()
}

/// Ce qui s'écrit en base : les noms, et la marque de ceux qui en portent une.
pub fn stored_hint_entries(dismissed: &Value, marks: &Value) -> Vec<Value> {
    let marks = normalize_hint_marks(marks);
    normalize_dismissed_hints(dismissed)
        .into_iter()
        .map(|hint| match marks.iter().find(|(known, _)| *known == hint) {
            Some((_, mark)) => {
                let mut entry = Map::new();
                entry.insert("hint".to_owned(), Value::String(hint.to_owned()));
                entry.insert("mark".to_owned(), Value::String(mark.clone()));
                Value::Object(entry)
            }
            None => Value::String(hint.to_owned()),
        })
        .collect()
}

/// Les rappels d'un compte, tels que `GET /api/preferences/hints` les rend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DismissedHints {
    /// Les rappels masqués, dans l'ordre du contrat.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub dismissed: Vec<&'static str>,
    /// La marque retenue au masquage, par rappel.
    #[ts(type = "Record<string, string>")]
    pub marks: Map<String, Value>,
    /// La liste fermée de ce fournisseur.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub known: Vec<&'static str>,
}

/// Les marques en objet JSON (`{ rappel: marque }`).
pub fn marks_object(marks: &[(&'static str, String)]) -> Map<String, Value> {
    marks
        .iter()
        .map(|(hint, mark)| ((*hint).to_owned(), Value::String(mark.clone())))
        .collect()
}

/// La réponse d'un serveur (`DismissedHintsResponse`), lue : un serveur
/// d'avant les marques n'en rend pas, un serveur d'avant `known` ne connaît
/// que `trailerHelp`.
pub fn read_hints_response(response: &Value) -> DismissedHints {
    DismissedHints {
        dismissed: normalize_dismissed_hints(response.get("dismissed").unwrap_or(&Value::Null)),
        marks: marks_object(&normalize_hint_marks(response.get("marks").unwrap_or(&Value::Null))),
        known: normalize_known_hints(response.get("known").unwrap_or(&Value::Null)),
    }
}
