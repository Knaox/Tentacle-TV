//! Les CHAPITRES du film (`.tl .ch`, le nom à côté du temps) : ceux que Jellyfin rend AVEC le titre —
//! le lecteur les a déjà en main, aucune demande de plus. PUR.
//!
//! Un nom que personne n'a écrit ne se montre pas tel quel : « Chapter 03 », un horodatage de
//! découpe automatique, un nom vide deviennent « Chapitre 3 », dans la langue de l'app.

use serde_json::Value;
use tentacle_gpui_kit::t;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// Un cran plus près que ceci du précédent, ou d'un bout du ruban, ne se dessine pas (points).
const CLOSEST: f32 = 10.0;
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

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// Son début, en secondes.
    pub at: f64,
    /// Son vrai nom ; `None` : il n'en a pas.
    name: Option<String>,
    /// Son rang, à partir de 1.
    rank: usize,
}

impl Chapter {
    pub fn label(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => t!("player:chrome.chapter", number = self.rank),
        }
    }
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
pub fn of(item: &Value) -> Vec<Chapter> {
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
    found.dedup_by(|later, first| (later.0 - first.0).abs() < 0.5);
    if found.len() < 2 {
        return Vec::new();
    }
    let number = |(index, (at, name)): (usize, (f64, Option<String>))| Chapter {
        at,
        name,
        rank: index + 1,
    };
    found.into_iter().enumerate().map(number).collect()
}

/// Le chapitre où l'on est à `seconds`.
pub fn at(chapters: &[Chapter], seconds: f64) -> Option<&Chapter> {
    chapters.iter().rev().find(|chapter| chapter.at <= seconds + 0.05)
}

/// Les crans du ruban (0 à 1) sur une barre large de `width` : ni au début, ni à la fin, ni l'un sur
/// l'autre.
pub fn notches(chapters: &[Chapter], duration: f64, width: f32) -> Vec<f32> {
    if duration <= 0.0 || width <= 0.0 {
        return Vec::new();
    }
    let gap = CLOSEST / width;
    let mut kept: Vec<f32> = Vec::new();
    for chapter in chapters {
        let at = (chapter.at / duration) as f32;
        let last = kept.last().copied().unwrap_or(0.0);
        if at - last >= gap && at <= 1.0 - gap {
            kept.push(at);
        }
    }
    kept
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
        assert!(of(&json!({})).is_empty());
        assert!(of(&film(&[(0.0, Some("Tout le film"))])).is_empty());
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
        let named: Vec<Option<String>> = of(&film(&list)).into_iter().map(|chapter| chapter.name).collect();
        assert_eq!(named[..4], [None, None, None, None]);
        assert_eq!(named[4].as_deref(), Some("L'assaut"));
        assert_eq!(named[5].as_deref(), Some("Chapter One"));
        // Un nom fait de chiffres seuls ne se distingue pas d'un numéro : il se compte.
        assert_eq!(named[6], None);
    }

    #[test]
    fn the_chapter_follows_the_position() {
        let list = of(&film(&[
            (300.0, Some("B")),
            (0.0, Some("A")),
            (300.2, Some("double")),
            (600.0, Some("C")),
        ]));
        assert_eq!(list.len(), 3);
        assert_eq!(at(&list, 0.0).map(Chapter::label).as_deref(), Some("A"));
        assert_eq!(at(&list, 299.9).map(Chapter::label).as_deref(), Some("A"));
        assert_eq!(at(&list, 300.0).map(Chapter::label).as_deref(), Some("B"));
        assert_eq!(at(&list, 9_000.0).map(Chapter::label).as_deref(), Some("C"));
        // Un premier chapitre qui ne commence pas à zéro : rien avant lui.
        let late = of(&film(&[(20.0, Some("A")), (90.0, Some("B"))]));
        assert_eq!(at(&late, 5.0), None);
    }

    #[test]
    fn the_notches_never_touch() {
        let list = of(&film(&[
            (0.0, None),
            (1.0, None),
            (50.0, None),
            (50.6, None),
            (99.9, None),
        ]));
        assert_eq!(notches(&list, 100.0, 1000.0), vec![0.01, 0.5]);
        assert_eq!(notches(&list, 0.0, 1000.0), Vec::<f32>::new());
    }
}
