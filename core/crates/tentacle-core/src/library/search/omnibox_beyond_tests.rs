//! L'omnibox au-delà de la bibliothèque — les cas de `omniboxModel.test.ts` (« À demander », puis un
//! groupe par extension, après tout ce qui se lit ici).
use serde_json::{Value, json};

use super::omnibox::{OmniboxSection, result_options};
use super::omnibox_beyond::{OmniboxBeyond, OmniboxMissing, beyond_options};
use super::omnibox_lines::line_of;

fn result(plugin: &str, ids: &[&str]) -> Value {
    json!({
        "provider": { "pluginId": plugin, "path": "/search", "personPath": null, "types": null,
            "label": "Pas encore sur le serveur", "source": plugin },
        "query": "dune", "correction": null, "complete": true, "moreHref": null,
        "items": ids.iter().map(|id| json!({ "id": id, "kind": "movie", "title": format!("Titre {id}"), "year": 2021.0,
            "subtitle": "Film · 2021", "imageUrl": null, "href": format!("/discover?media=movie:{id}"),
            "badge": { "label": "Demandé", "tone": "info" } })).collect::<Vec<_>>(),
    })
}

fn beyond() -> OmniboxBeyond {
    OmniboxBeyond {
        missing: vec![OmniboxMissing {
            item: json!({ "Id": "s1", "Name": "Breaking Bad", "Type": "Series", "imageUrl": "https://x/p.jpg" }),
            key: "tv:1396".to_owned(),
            count: 2,
        }],
        external: vec![
            serde_json::from_value(result("ext", &["1", "2"])).expect("résultat"),
            serde_json::from_value(result("autre", &["3"])).expect("résultat"),
        ],
    }
}

#[test]
fn what_is_beyond_comes_after_the_library_and_before_the_facets() {
    let page =
        json!({ "movies": [{ "item": { "Id": "m1", "Name": "Dune" } }], "genres": [{ "name": "Drame", "count": 3 }] });
    let options = result_options(Some(&page), &[], "dune", beyond_options(&beyond()));
    let sections: Vec<OmniboxSection> = options.iter().map(|option| option.section).collect();
    assert_eq!(
        sections,
        [
            OmniboxSection::Movies,
            OmniboxSection::Missing,
            OmniboxSection::External,
            OmniboxSection::External,
            OmniboxSection::External,
            OmniboxSection::Facets,
            OmniboxSection::All
        ]
    );
    let groups: Vec<Option<&str>> = options.iter().map(|option| option.group.as_deref()).collect();
    assert_eq!(
        groups[2..5],
        [Some("external:ext"), Some("external:ext"), Some("external:autre")]
    );
    assert_eq!(options[2].key, "external:ext:1");
}

#[test]
fn a_series_to_complete_opens_its_sheet_and_an_external_title_its_page() {
    let options = beyond_options(&beyond());
    let missing = line_of(&options[0], "fr");
    assert_eq!(missing.title, "Breaking Bad");
    assert_eq!(missing.path, None, "↵ ouvre la feuille des saisons");
    let reason = missing.reason.expect("« 2 saisons à demander »");
    assert_eq!(reason.key.as_deref(), Some("requests:missingSeasons"));
    assert_eq!(reason.params[0].value, "2");
    let external = line_of(&options[1], "fr");
    assert_eq!(external.path.as_deref(), Some("/discover?media=movie:1"));
    assert_eq!(external.badge.map(|badge| badge.label), Some("Demandé".to_owned()));
    assert_eq!(external.meta[0].text.as_deref(), Some("Film · 2021"));
}
