//! LES REPÈRES d'un mur : ce que le bord de l'écran dit d'une bibliothèque selon son tri. Par titre, des lettres ; par
//! année, des décennies ; par note, des notes ; par ajout, des années ; par durée, des demi-heures. La couleur a mieux :
//! son ruban (`ribbon`).
//!
//! Un repère commence là où l'ordre REÇU change de lettre ou de décennie : rien n'est trié de nouveau ici.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::groups::model::decade_of;
use crate::library::search::search_labels::SearchText;
use crate::library::search::text::normalize_search;

/// Au-delà, le bord ne se lirait plus : il n'en dit rien.
const MOST: usize = 48;
/// Les idéogrammes et les syllabaires : une lettre par titre ou presque.
const FIRST_IDEOGRAM: char = '\u{2E80}';
const TICKS_PER_MINUTE: f64 = 600_000_000.0;

/// Où un mur change de lettre, de décennie…
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WallMark {
    /// Le rang du premier titre de ce repère.
    pub at: u32,
    /// Ce qui tient au bord de l'écran : « M », « 90 », « 8 ».
    pub short: String,
    /// Ce que le doigt lit en grand : « M », « Années 1990 », « De 8 à 9 ».
    pub name: SearchText,
}

type Said = (String, SearchText);

fn unknown(key: &str) -> Said {
    ("–".to_owned(), SearchText::key(key, &[]))
}

/// « É » se range avec « E » ; un chiffre, un signe : « # ».
fn letter(item: &MediaItem) -> Said {
    let sorted = item.sort_name.as_deref().unwrap_or(&item.name);
    let first = normalize_search(sorted).chars().next();
    let letter = first
        .filter(|c| c.is_alphabetic() && *c < FIRST_IDEOGRAM)
        .map_or_else(|| "#".to_owned(), |c| c.to_uppercase().collect());
    let name = SearchText::text(letter.clone());
    (letter, name)
}

fn decade(item: &MediaItem) -> Said {
    let Some(year) = item.production_year.filter(|year| *year > 0) else {
        return unknown("mue:library.markNoYear");
    };
    let decade = decade_of(year);
    let name = SearchText::key("library:groupDecade", &[("decade", decade.to_string())]);
    (format!("{:02}", decade % 100), name)
}

fn rating(item: &MediaItem) -> Said {
    let Some(rating) = item.community_rating.filter(|rating| *rating > 0.0) else {
        return unknown("library:groupNoRating");
    };
    let floor = rating.floor() as i64;
    let to = [("min", floor.to_string()), ("max", (floor + 1).to_string())];
    let name = if floor >= 10 {
        SearchText::text("10")
    } else {
        SearchText::key("library:groupRatingBetween", &to)
    };
    (floor.to_string(), name)
}

fn added(item: &MediaItem) -> Said {
    let year = (item.date_created.as_deref().and_then(|date| date.get(..4)))
        .filter(|year| *year > "0001" && year.bytes().all(|byte| byte.is_ascii_digit()));
    match year {
        Some(year) => {
            let name = SearchText::key("mue:library.markAdded", &[("year", year.to_owned())]);
            (year[2..].to_owned(), name)
        }
        None => unknown("mue:library.markNoDate"),
    }
}

/// « 1 h », « 1 h 30 ».
fn half_hours(count: i64) -> String {
    match (count / 2, count % 2) {
        (0, _) => "30 min".to_owned(),
        (hours, 0) => format!("{hours} h"),
        (hours, _) => format!("{hours} h 30"),
    }
}

/// Trois heures et plus : un seul repère, ils sont peu.
const LONGEST: i64 = 6;

fn runtime(item: &MediaItem) -> Said {
    let Some(ticks) = item.run_time_ticks.filter(|ticks| *ticks > 0) else {
        return unknown("mue:library.markNoLength");
    };
    let half = ((ticks as f64 / TICKS_PER_MINUTE / 30.0).floor() as i64).min(LONGEST);
    let name = match half {
        0 => SearchText::key("mue:library.markShorter", &[("max", half_hours(1))]),
        LONGEST => SearchText::key("mue:library.markLonger", &[("min", half_hours(LONGEST))]),
        _ => SearchText::key(
            "library:groupRatingBetween",
            &[("min", half_hours(half)), ("max", half_hours(half + 1))],
        ),
    };
    let short = match (half / 2, half % 2) {
        (0, 0) => "0h".to_owned(),
        (0, _) => "½h".to_owned(),
        (hours, 0) => format!("{hours}h"),
        (hours, _) => format!("{hours}h½"),
    };
    (short, name)
}

/// Les repères de ces titres, dans l'ordre où Jellyfin les a rangés. Vide : ce tri n'en a pas, ou il y en aurait trop.
/// PUR.
pub fn marks_of<'a>(items: impl Iterator<Item = &'a MediaItem>, sort_by: &str) -> Vec<WallMark> {
    let say: fn(&MediaItem) -> Said = match sort_by {
        "SortName" => letter,
        "ProductionYear" => decade,
        "CommunityRating" => rating,
        "DateCreated" => added,
        "Runtime" => runtime,
        _ => return Vec::new(),
    };
    let mut marks: Vec<WallMark> = Vec::new();
    for (at, item) in (0u32..).zip(items) {
        let (short, name) = say(item);
        if marks.last().is_none_or(|last| last.name != name) {
            marks.push(WallMark { at, short, name });
        }
        if marks.len() > MOST {
            return Vec::new();
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn said(sort_by: &str, items: &[Value]) -> Vec<(u32, String, String)> {
        let items: Vec<MediaItem> = items
            .iter()
            .map(|item| {
                let mut whole = json!({ "Id": "f", "Name": "Film", "Type": "Movie" });
                let fields = item.as_object().unwrap().clone();
                whole.as_object_mut().unwrap().extend(fields);
                serde_json::from_value(whole).unwrap()
            })
            .collect();
        let word = |text: SearchText| match text.key {
            Some(key) => (text.params.iter()).fold(key, |out, param| format!("{out} {}", param.value)),
            None => text.text.unwrap_or_default(),
        };
        (marks_of(items.iter(), sort_by).into_iter())
            .map(|mark| (mark.at, mark.short, word(mark.name)))
            .collect()
    }

    fn mark(at: u32, short: &str, name: &str) -> (u32, String, String) {
        (at, short.to_owned(), name.to_owned())
    }

    #[test]
    fn by_title_the_edge_says_letters() {
        let named = |name: &str| json!({ "Name": name });
        let sorted = json!({ "Name": "The Third Man", "SortName": "third man" });
        assert_eq!(
            said(
                "SortName",
                &[
                    named("12 hommes"),
                    named("«Amer»"),
                    named("Écho"),
                    named("Eden"),
                    sorted,
                    named("千と千尋")
                ]
            ),
            [
                mark(0, "#", "#"),
                mark(1, "A", "A"),
                mark(2, "E", "E"),
                mark(4, "T", "T"),
                mark(5, "#", "#")
            ]
        );
    }

    #[test]
    fn by_year_by_rating_and_by_arrival() {
        let year = |year: i32| json!({ "ProductionYear": year });
        assert_eq!(
            said("ProductionYear", &[year(2003), year(1999), year(1990), json!({})]),
            [
                mark(0, "00", "library:groupDecade 2000"),
                mark(1, "90", "library:groupDecade 1990"),
                mark(3, "–", "mue:library.markNoYear")
            ]
        );
        let rated = |rating: f64| json!({ "CommunityRating": rating });
        assert_eq!(
            said("CommunityRating", &[rated(10.0), rated(8.9), rated(8.0), rated(0.0)]),
            [
                mark(0, "10", "10"),
                mark(1, "8", "library:groupRatingBetween 8 9"),
                mark(3, "–", "library:groupNoRating")
            ]
        );
        let came = |date: &str| json!({ "DateCreated": date });
        assert_eq!(
            said(
                "DateCreated",
                &[
                    came("2026-12-01T10:00:00Z"),
                    came("2026-01-01T10:00:00Z"),
                    came("2024-05-05T10:00:00Z"),
                    json!({})
                ]
            ),
            [
                mark(0, "26", "mue:library.markAdded 2026"),
                mark(2, "24", "mue:library.markAdded 2024"),
                mark(3, "–", "mue:library.markNoDate")
            ]
        );
    }

    #[test]
    fn by_length_half_an_hour_each() {
        let lasts = |minutes: i64| json!({ "RunTimeTicks": minutes * 600_000_000 });
        assert_eq!(
            said(
                "Runtime",
                &[lasts(12), lasts(95), lasts(119), lasts(120), lasts(250), json!({})]
            ),
            [
                mark(0, "0h", "mue:library.markShorter 30 min"),
                mark(1, "1h½", "library:groupRatingBetween 1 h 30 2 h"),
                mark(3, "2h", "library:groupRatingBetween 2 h 2 h 30"),
                mark(4, "3h", "mue:library.markLonger 3 h"),
                mark(5, "–", "mue:library.markNoLength"),
            ]
        );
    }

    #[test]
    fn a_sort_without_marks_or_with_too_many_says_nothing() {
        assert!(said("Color", &[json!({})]).is_empty());
        let mixed: Vec<Value> = (0..60)
            .map(|n| json!({ "Name": if n % 2 == 0 { "A" } else { "B" } }))
            .collect();
        assert!(
            said("SortName", &mixed).is_empty(),
            "un ordre qui n'est pas celui des lettres"
        );
    }
}
