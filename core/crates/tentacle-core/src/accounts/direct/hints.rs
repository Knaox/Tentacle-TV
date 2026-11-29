//! Les rappels masqués du compte en mode direct : le MÊME document que celui
//! du serveur (`/api/preferences/hints`), rangé chez Jellyfin
//! (`jellyfin_prefs`). Masquer de nouveau remplace la marque ; masquer sans
//! marque l'efface ; réafficher l'oublie — la règle de la route du serveur.

use serde_json::Value;

use crate::accounts::hints::{
    DISMISSIBLE_HINTS, DismissedHints, is_hint_mark, known_hint, marks_object, normalize_dismissed_hints,
    normalize_hint_marks, stored_hint_entries,
};

/// Les rappels du compte, lus dans le document rangé (rien : aucun masqué).
/// En direct, le cœur sait retenir TOUS les rappels de la liste fermée.
pub fn direct_hints(stored: Option<&Value>) -> DismissedHints {
    let stored = stored.unwrap_or(&Value::Null);
    let dismissed = normalize_dismissed_hints(stored);
    let marks = normalize_hint_marks(stored);
    DismissedHints {
        // Seule la marque d'un rappel masqué se rend (la réponse du serveur).
        marks: marks_object(
            &marks
                .into_iter()
                .filter(|(hint, _)| dismissed.contains(hint))
                .collect::<Vec<_>>(),
        ),
        dismissed,
        known: DISMISSIBLE_HINTS.to_vec(),
    }
}

/// Pourquoi un rappel n'a pas pu être masqué. Liste FERMÉE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintRefusal {
    /// Le rappel n'est pas dans la liste fermée.
    UnknownHint,
    /// La marque n'est pas une version (`[\w.+-]`, 32 caractères au plus).
    InvalidMark,
}

impl HintRefusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::UnknownHint => "accounts_hint_unknown",
            Self::InvalidMark => "accounts_hint_mark_invalid",
        }
    }
}

/// Un rappel et sa marque, bien formés — ce que le serveur refuserait aussi.
pub fn checked_hint(hint: &str, mark: Option<&str>) -> Result<&'static str, HintRefusal> {
    let hint = known_hint(hint).ok_or(HintRefusal::UnknownHint)?;
    if mark.is_some_and(|mark| !is_hint_mark(&Value::String(mark.to_owned()))) {
        return Err(HintRefusal::InvalidMark);
    }
    Ok(hint)
}

/// Masquer (`dismissed`) ou réafficher UN rappel : le document à ranger
/// ensuite. Rien : plus rien de masqué, le document est RETIRÉ.
pub fn direct_set_hint(
    stored: Option<&Value>,
    hint: &str,
    dismissed: bool,
    mark: Option<&str>,
) -> Result<Option<Value>, HintRefusal> {
    let hint = checked_hint(hint, mark)?;
    let current = direct_hints(stored);
    let mut marks = current.marks.clone();
    marks.remove(hint);
    if let Some(mark) = mark.filter(|_| dismissed) {
        marks.insert(hint.to_owned(), Value::String(mark.to_owned()));
    }
    let mut names: Vec<Value> = current
        .dismissed
        .iter()
        .filter(|name| **name != hint)
        .map(|name| Value::from(*name))
        .collect();
    if dismissed {
        names.push(Value::from(hint));
    }
    let entries = stored_hint_entries(&Value::Array(names), &Value::Object(marks));
    Ok((!entries.is_empty()).then_some(Value::Array(entries)))
}
