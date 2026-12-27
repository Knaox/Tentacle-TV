//! Les CHAPITRES d'un titre : ceux que Jellyfin rend AVEC lui, aucune demande de plus.
//!
//! Un nom que personne n'a écrit ne se montre pas tel quel : « Chapter 03 », un horodatage de découpe automatique, un nom
//! vide n'en sont pas un — l'app écrit « Chapitre 3 » dans sa langue, d'après le rang.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// Deux débuts plus proches que ceci sont le même chapitre (secondes).
const SAME_START_S: f64 = 0.5;
/// Les mots que les outils de découpe mettent devant un numéro.
const GENERIC: [&str; 9] = [
    "chapter",
    "chapitre",
    "kapitel",
    "capítulo",
    "capitulo",
    "capitolo",
    "hoofdstuk",
    "kapittel",
    "kapitola",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackWatchChapter")]
pub struct WatchChapter {
    /// Son début, en secondes.
    pub at_seconds: f64,
    /// Son vrai nom ; `null` : il n'en a pas, son rang le nomme.
    pub name: Option<String>,
    /// Son rang, à partir de 1.
    pub rank: u32,
}

/// Un nom qui dit quelque chose, ou rien.
fn real_name(raw: Option<&str>) -> Option<String> {
    let name = raw?.trim();
    let digits = |text: &str| text.chars().all(|c| c.is_ascii_digit() || " :.,-#n°".contains(c));
    let lower = name.to_lowercase();
    let after = GENERIC
        .iter()
        .find_map(|word| lower.strip_prefix(word))
        .unwrap_or(&lower);
    (!digits(after)).then(|| name.to_owned())
}

/// Les chapitres d'un titre (`Chapters` de Jellyfin), dans l'ordre. Un seul chapitre n'en est pas un.
pub fn chapters_of(item: &Value) -> Vec<WatchChapter> {
    let raw = item.get("Chapters").and_then(Value::as_array);
    let mut found: Vec<(f64, Option<String>)> = raw
        .into_iter()
        .flatten()
        .filter_map(|chapter| {
            let at = chapter.get("StartPositionTicks")?.as_f64()? / TICKS_PER_SECOND;
            let name = real_name(chapter.get("Name").and_then(Value::as_str));
            (at >= 0.0).then_some((at, name))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.dedup_by(|later, first| (later.0 - first.0).abs() < SAME_START_S);
    if found.len() < 2 {
        return Vec::new();
    }
    let ranks = 1_u32..;
    let named = found.into_iter().zip(ranks);
    named
        .map(|((at_seconds, name), rank)| WatchChapter { at_seconds, name, rank })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn film(chapters: &[(f64, Option<&str>)]) -> Value {
        let list: Vec<Value> = chapters
            .iter()
            .map(|(at, name)| json!({ "StartPositionTicks": at * TICKS_PER_SECOND, "Name": name }))
            .collect();
        json!({ "Chapters": list })
    }

    #[test]
    fn a_film_without_real_chapters_has_none() {
        assert!(chapters_of(&json!({})).is_empty());
        assert!(chapters_of(&film(&[(0.0, Some("Tout le film"))])).is_empty());
    }

    #[test]
    fn the_name_that_nobody_wrote_becomes_a_number() {
        let names = [
            Some("Chapter 1"),
            Some("chapitre 02"),
            None,
            Some("00:10:00.000"),
            Some("L'assaut"),
            Some("Chapter One"),
            Some("1917"),
        ];
        let list: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| (i as f64 * 60.0, *name))
            .collect();
        let named: Vec<Option<String>> = chapters_of(&film(&list))
            .into_iter()
            .map(|chapter| chapter.name)
            .collect();
        assert_eq!(named[..4], [None, None, None, None]);
        assert_eq!(named[4].as_deref(), Some("L'assaut"));
        assert_eq!(named[5].as_deref(), Some("Chapter One"));
        // Un nom fait de chiffres seuls ne se distingue pas d'un numéro : il se compte.
        assert_eq!(named[6], None);
    }

    #[test]
    fn two_starts_that_touch_are_one_chapter() {
        let list = chapters_of(&film(&[
            (300.0, Some("B")),
            (0.0, Some("A")),
            (300.2, Some("double")),
            (600.0, Some("C")),
        ]));
        let told: Vec<_> = list.iter().map(|chapter| (chapter.at_seconds, chapter.rank)).collect();
        assert_eq!(told, [(0.0, 1), (300.0, 2), (600.0, 3)]);
    }
}
