//! Où mène chaque option de la palette (`optionPath`).
use serde_json::json;

use super::*;
use crate::library::search::omnibox::{OmniboxOption, OmniboxSection, OmniboxTarget};

#[test]
fn each_option_leads_where_the_reference_leads() {
    let option = |section, target| OmniboxOption {
        key: "k".to_owned(),
        section,
        group: None,
        target,
    };
    let film = option(
        OmniboxSection::Top,
        OmniboxTarget::Item {
            hit: json!({ "item": { "Id": "m", "Name": "Metropolis", "Type": "Movie" } }),
        },
    );
    let line = line_of(&film, "fr");
    assert_eq!(line.path.as_deref(), Some("/media/m"));
    assert_eq!(
        line.play_id.as_deref(),
        Some("m"),
        "le meilleur résultat, un film : « Lire »"
    );
    let person = option(
        OmniboxSection::People,
        OmniboxTarget::Person {
            person: json!({ "id": "p1", "name": "Fritz Lang", "roles": [], "count": 2 }),
        },
    );
    assert_eq!(
        line_of(&person, "fr").path.as_deref(),
        Some("/search?person=p1&name=Fritz%20Lang")
    );
    let genre = option(
        OmniboxSection::Facets,
        OmniboxTarget::Facet {
            kind: "genre".to_owned(),
            facet: json!({ "name": "science-fiction", "count": 4 }),
        },
    );
    let line = line_of(&genre, "fr");
    assert_eq!(line.title, "Science-fiction");
    assert_eq!(line.path.as_deref(), Some("/search?genre=science-fiction"));
    let recent = option(
        OmniboxSection::Recent,
        OmniboxTarget::Recent {
            query: "metro".to_owned(),
        },
    );
    assert_eq!(line_of(&recent, "fr").path, None, "une récente remplit le champ");
}

#[test]
fn the_page_writes_its_top_hit_and_its_facets() {
    let page = json!({
        "top": { "kind": "item", "hit": { "item": { "Id": "m", "Name": "Metropolis", "Type": "Movie", "backdropUrl": "b" } } },
        "genres": [{ "name": "drame", "count": 3 }],
        "studios": [{ "name": "UFA", "count": 1 }],
    });
    let lines = page_lines(page, "fr");
    assert_eq!(lines.top.as_ref().map(|top| top.title.as_str()), Some("Metropolis"));
    assert_eq!(lines.top_backdrop.as_deref(), Some("b"));
    assert!(!lines.top_is_person);
    let titles: Vec<&str> = lines.facets.iter().map(|facet| facet.title.as_str()).collect();
    assert_eq!(titles, ["Drame", "UFA"]);
}
