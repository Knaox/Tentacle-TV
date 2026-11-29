//! La licence d'un titre, comme `useMediaLicense`.

use serde_json::json;

use super::resolve_license;

#[test]
fn a_known_open_movie_is_found_by_title_and_year() {
    let item = json!({ "Name": "sintel", "ProductionYear": 2010 });
    let found = resolve_license(&item).expect("Sintel est connu");
    assert_eq!(found.license.r#type, "CC-BY-4.0");
    assert_eq!(found.attribution.source_name, "Blender Foundation");
    assert_eq!(found.attribution.creators[0].name, "Colin Levy");
    // Une autre année : ce n'est pas lui, et sans étiquette, aucune licence.
    assert_eq!(
        resolve_license(&json!({ "Name": "Sintel", "ProductionYear": 2011 })),
        None
    );
}

#[test]
fn a_license_tag_builds_the_attribution_from_the_metadata() {
    let item = json!({
        "Name": "Court",
        "Tags": ["Animation", " cc-by-sa-4.0 "],
        "People": [
            { "Name": "Réalisatrice", "Type": "Director" },
            { "Name": "Acteur", "Type": "Actor" },
            { "Name": "Musicien", "Type": "Composer" }
        ],
        "Studios": [{ "Name": "Studio Libre" }],
        "ExternalUrls": [
            { "Name": "IMDb", "Url": "https://www.imdb.com/title/tt1" },
            { "Name": "Site", "Url": "https://exemple.org/court" }
        ]
    });
    let found = resolve_license(&item).expect("l'étiquette nomme une licence");
    assert_eq!(found.license.r#type, "CC-BY-SA-4.0");
    let roles: Vec<&str> = found
        .attribution
        .creators
        .iter()
        .map(|creator| creator.role.as_str())
        .collect();
    assert_eq!(roles, ["Director", "Composer"], "les acteurs n'y sont pas");
    assert_eq!(found.attribution.copyright_notice, "\u{a9} Studio Libre");
    assert_eq!(found.attribution.source_url, "https://exemple.org/court");
    assert_eq!(found.attribution.source_name, "Site");
}

#[test]
fn without_studio_the_holder_is_the_first_creator_then_the_title() {
    let item = json!({ "Name": "Seul", "Tags": ["CC0-1.0"] });
    let found = resolve_license(&item).unwrap();
    assert_eq!(found.attribution.copyright_notice, "\u{a9} Seul");
    assert_eq!(found.attribution.source_url, "");
    assert_eq!(resolve_license(&json!({ "Name": "Rien", "Tags": ["Drame"] })), None);
}
