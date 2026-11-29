//! La parité de ce qu'une extension donne à parcourir avec le TypeScript (`musicBrowse.parity.test.ts`) : cas
//! communs `core/parity/octave/extension-browse.cases.json` — une page lue, des pages fusionnées, les suggestions,
//! les ambiances.

use serde::Deserialize;
use serde_json::Value;

use super::browse::{merge_pages, read_search_page, read_suggestions};
use super::moods::{read_mood, read_moods, shade};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "rule", rename_all = "camelCase")]
enum Ask {
    Page {
        raw: Value,
        query: String,
    },
    Merge {
        pages: Vec<Value>,
        recordings: Vec<String>,
        releases: Vec<String>,
    },
    Suggestions {
        raw: Value,
    },
    Mood {
        raw: Value,
    },
    Moods {
        raw: Value,
    },
    Shade {
        color: String,
        amount: f64,
    },
}

fn answer(ask: &Ask) -> Value {
    match ask {
        Ask::Page { raw, query } => read_search_page(raw, query).unwrap_or(Value::Null),
        Ask::Merge {
            pages,
            recordings,
            releases,
        } => {
            // Comme l'écran : chaque page est LUE avant d'être fusionnée.
            let read: Vec<Value> = pages.iter().filter_map(|raw| read_search_page(raw, "aube")).collect();
            merge_pages(&read, recordings, releases)
        }
        Ask::Suggestions { raw } => Value::Array(read_suggestions(raw)),
        Ask::Mood { raw } => read_mood(raw).unwrap_or(Value::Null),
        Ask::Moods { raw } => Value::Array(read_moods(raw)),
        Ask::Shade { color, amount } => Value::String(shade(color, *amount)),
    }
}

#[test]
fn what_an_extension_gives_to_browse_reads_as_the_typescript_does() {
    let cases = parity::load::<Ask, Value>("octave/extension-browse.cases.json");
    assert!(cases.len() >= 50, "trop peu de cas : {}", cases.len());
    for case in cases {
        assert_eq!(answer(&case.input), case.expected, "{}", case.name);
    }
}
