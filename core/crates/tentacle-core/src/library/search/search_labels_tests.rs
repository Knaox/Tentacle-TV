//! Les textes d'un résultat : les cas de `searchLabels.test.ts` et `searchHighlight.test.ts`.
use serde_json::json;

use super::*;

fn keys(parts: &[SearchText]) -> Vec<String> {
    parts
        .iter()
        .map(|part| part.key.clone().or_else(|| part.text.clone()).unwrap_or_default())
        .collect()
}

#[test]
fn an_item_says_its_kind_years_and_rating_in_the_language() {
    let movie = json!({ "Type": "Movie", "ProductionYear": 1927, "CommunityRating": 8.1 });
    assert_eq!(keys(&item_meta(&movie, "fr")), ["search:type_Movie", "1927", "★ 8,1"]);
    assert_eq!(keys(&item_meta(&movie, "en")), ["search:type_Movie", "1927", "★ 8.1"]);
    let whole = json!({ "Type": "Movie", "ProductionYear": 2020, "CommunityRating": 7.0 });
    assert_eq!(keys(&item_meta(&whole, "fr")), ["search:type_Movie", "2020", "★ 7"]);
    let running = json!({ "Type": "Series", "ProductionYear": 2019, "Status": "Continuing" });
    assert_eq!(keys(&item_meta(&running, "fr"))[1], "2019–");
    let ended = json!({ "Type": "Series", "ProductionYear": 2008, "EndDate": "2013-09-29T00:00:00Z" });
    assert_eq!(keys(&item_meta(&ended, "fr"))[1], "2008–2013");
    let saga = json!({ "Type": "BoxSet", "ChildCount": 3 });
    let parts = item_meta(&saga, "fr");
    assert_eq!(keys(&parts), ["search:type_BoxSet", "search:titles"]);
    assert_eq!(parts[1].params[0].value, "3");
}

#[test]
fn the_reason_names_the_person_or_the_field() {
    let actor = json!({ "match": { "field": "people", "value": "Brigitte Helm", "role": "Producer" } });
    assert_eq!(
        match_reason(&actor).unwrap().key.as_deref(),
        Some("search:match_people_Actor")
    );
    let director = json!({ "match": { "field": "people", "value": "Fritz Lang", "role": "Director" } });
    assert_eq!(
        match_reason(&director).unwrap().key.as_deref(),
        Some("search:match_people_Director")
    );
    let studio = json!({ "match": { "field": "studio", "value": "UFA" } });
    assert_eq!(
        match_reason(&studio).unwrap().key.as_deref(),
        Some("search:match_studio")
    );
    assert_eq!(
        match_reason(&json!({ "match": { "field": "name", "value": "x" } })),
        None
    );
    assert_eq!(match_reason(&json!({ "match": { "field": "genre" } })), None);
}

#[test]
fn a_person_says_two_roles_then_the_titles() {
    let person = json!({ "roles": ["Producer", "Actor", "Director", "Writer"], "count": 3 });
    let (meta, tail) = person_meta(&person);
    assert_eq!(keys(&meta), ["search:role_Actor", "search:role_Director"]);
    assert_eq!(tail.unwrap().key.as_deref(), Some("search:titles"));
    let (meta, tail) = person_meta(&json!({ "roles": [], "count": 1 }));
    assert_eq!(keys(&meta), ["search:titles"]);
    assert_eq!(tail, None);
    assert_eq!(initials("Gustav Fröhlich"), "GF");
    assert_eq!(initials("Cher"), "C");
}

#[test]
fn the_completion_follows_a_title_that_starts_with_the_typing() {
    assert_eq!(inline_completion("metro", "Metropolis").as_deref(), Some("polis"));
    assert_eq!(inline_completion("Métro", "métropole").as_deref(), Some("pole"));
    assert_eq!(inline_completion("polis", "Metropolis"), None);
    assert_eq!(inline_completion("Metropolis", "Metropolis"), None);
    assert_eq!(inline_completion("  ", "Metropolis"), None);
}
