//! LES TEXTES D'UN RÉSULTAT DE RECHERCHE — `searchLabels.ts` et `searchHighlight.ts` de shared :
//! la méta d'un titre (`itemMeta`) et d'une personne (`personMeta`), la raison de la
//! correspondance (`matchReason`), les initiales, la complétion en ligne (`inlineCompletion`).
//! Les textes sont des CLÉS (espace `search`) que le client traduit ; une note s'écrit ici, dans
//! la langue demandée (`toLocaleString`, une décimale au plus).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Un texte : une clé à traduire (avec ses paramètres), ou un texte tel quel.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchText {
    pub key: Option<String>,
    pub text: Option<String>,
    pub params: Vec<SearchTextParam>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SearchTextParam {
    pub name: String,
    pub value: String,
}

impl SearchText {
    pub(crate) fn key(key: impl Into<String>, params: &[(&str, String)]) -> Self {
        Self {
            key: Some(key.into()),
            text: None,
            params: params
                .iter()
                .map(|(name, value)| SearchTextParam {
                    name: (*name).to_owned(),
                    value: value.clone(),
                })
                .collect(),
        }
    }

    pub(crate) fn text(text: impl Into<String>) -> Self {
        Self {
            key: None,
            text: Some(text.into()),
            params: Vec::new(),
        }
    }
}

pub(super) fn text_at(value: &Value, pointer: &str) -> Option<String> {
    value.pointer(pointer).and_then(Value::as_str).map(str::to_owned)
}

pub(super) fn number(value: &Value, pointer: &str) -> Option<f64> {
    value.pointer(pointer).and_then(Value::as_f64)
}

/// `toLocaleString(locale, { maximumFractionDigits: 1 })` pour une note.
pub fn rating_text(rating: f64, locale: &str) -> String {
    let rounded = (rating * 10.0).round() / 10.0;
    let text = if rounded.fract() == 0.0 {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded:.1}")
    };
    if locale.starts_with("fr") {
        text.replace('.', ",")
    } else {
        text
    }
}

/// `years` : l'année ; une série, sa plage (« 2008–2013 », « 2019– » en cours).
fn years(item: &Value) -> Option<String> {
    let year = number(item, "/ProductionYear")? as i64;
    if text_at(item, "/Type").as_deref() != Some("Series") {
        return Some(year.to_string());
    }
    let end = text_at(item, "/EndDate").and_then(|date| date.get(0..4)?.parse::<i64>().ok());
    Some(match end {
        Some(end) if end != year => format!("{year}–{end}"),
        _ if text_at(item, "/Status").as_deref() == Some("Continuing") => format!("{year}–"),
        _ => year.to_string(),
    })
}

/// `itemMeta` : type, années, nombre de titres d'une collection, note.
pub fn item_meta(item: &Value, locale: &str) -> Vec<SearchText> {
    let kind = text_at(item, "/Type").unwrap_or_default();
    let mut parts = vec![SearchText::key(format!("search:type_{kind}"), &[])];
    parts.extend(years(item).map(SearchText::text));
    if kind == "BoxSet"
        && let Some(count) = number(item, "/ChildCount").filter(|count| *count > 0.0)
    {
        parts.push(SearchText::key(
            "search:titles",
            &[("count", (count as i64).to_string())],
        ));
    }
    if let Some(rating) = number(item, "/CommunityRating").filter(|rating| *rating != 0.0) {
        parts.push(SearchText::text(format!("★ {}", rating_text(rating, locale))));
    }
    parts
}

const MATCH_ROLES: [&str; 4] = ["Actor", "Director", "Writer", "Creator"];

/// `matchReason` : pourquoi ce titre est trouvé (une personne, le titre original, un genre, un studio).
pub fn match_reason(hit: &Value) -> Option<SearchText> {
    let value = text_at(hit, "/match/value").filter(|value| !value.is_empty())?;
    match text_at(hit, "/match/field")?.as_str() {
        "people" => {
            let role = text_at(hit, "/match/role").filter(|role| MATCH_ROLES.contains(&role.as_str()));
            let role = role.unwrap_or_else(|| "Actor".to_owned());
            Some(SearchText::key(
                format!("search:match_people_{role}"),
                &[("name", value)],
            ))
        }
        field @ ("originalTitle" | "genre" | "studio") => {
            Some(SearchText::key(format!("search:match_{field}"), &[("value", value)]))
        }
        _ => None,
    }
}

/// `personMeta` : deux rôles au plus, puis le nombre de titres.
pub fn person_meta(person: &Value) -> (Vec<SearchText>, Option<SearchText>) {
    let roles: Vec<SearchText> = person
        .get("roles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|role| MATCH_ROLES.contains(role))
        .take(2)
        .map(|role| SearchText::key(format!("search:role_{role}"), &[]))
        .collect();
    let count = number(person, "/count").unwrap_or(0.0) as i64;
    let titles = SearchText::key("search:titles", &[("count", count.to_string())]);
    if roles.is_empty() {
        (vec![titles], None)
    } else {
        (roles, Some(titles))
    }
}

/// `initials` : la première lettre du premier et du dernier mot, en capitales.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|word| word.chars().next());
    let last = (words.len() > 1)
        .then(|| words.last().and_then(|word| word.chars().next()))
        .flatten();
    first.into_iter().chain(last).collect::<String>().to_uppercase()
}

/// `inlineCompletion` : la suite d'un titre qui COMMENCE par la saisie (casse ignorée).
pub fn inline_completion(typed: &str, title: &str) -> Option<String> {
    if typed.trim().is_empty() || title.chars().count() <= typed.chars().count() {
        return None;
    }
    let cut = title.char_indices().nth(typed.chars().count()).map(|(at, _)| at)?;
    (title[..cut].to_lowercase() == typed.to_lowercase()).then(|| title[cut..].to_owned())
}

#[cfg(test)]
#[path = "search_labels_tests.rs"]
mod tests;
