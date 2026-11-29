//! La palette de recherche : les cas d'`omniboxModel.test.ts`.

use serde_json::json;

use super::omnibox::{OmniboxSection, OmniboxTarget, result_options, step_index, zero_options};

#[test]
fn les_options_suivent_l_ordre_de_l_ecran_et_finissent_par_tout_voir() {
    let page = json!({
        "top": { "kind": "item", "hit": { "item": { "Id": "m1", "Name": "Interstellar" } } },
        "movies": [{ "item": { "Id": "m2" } }],
        "series": [{ "item": { "Id": "s1" } }],
        "collections": [],
        "people": [{ "id": "p1", "name": "Nolan" }],
        "genres": [{ "name": "Drame", "count": 3 }],
        "studios": [{ "name": "Warner", "count": 2 }]
    });
    let episodes = vec![json!({ "Id": "e1" })];
    let options = result_options(Some(&page), &episodes, " inter ", Vec::new());
    let keys: Vec<&str> = options.iter().map(|option| option.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "top:m1",
            "movies:m2",
            "series:s1",
            "people:p1",
            "episodes:e1",
            "genre:Drame",
            "studio:Warner",
            "all"
        ]
    );
    assert_eq!(
        options.last().map(|option| &option.target),
        Some(&OmniboxTarget::All { query: "inter".into() })
    );
}

#[test]
fn une_personne_en_tete_est_une_personne() {
    let page = json!({ "top": { "kind": "person", "hit": { "id": "p9", "name": "Tom" } } });
    let options = result_options(Some(&page), &[], "tom", Vec::new());
    assert_eq!(options[0].key, "top:p9");
    assert!(matches!(options[0].target, OmniboxTarget::Person { .. }));
}

#[test]
fn la_barre_vide_propose_recentes_reprises_et_genres() {
    let resume: Vec<_> = (0..6).map(|n| json!({ "Id": format!("r{n}") })).collect();
    let genres: Vec<_> = (0..20)
        .map(|n| json!({ "name": format!("g{n}"), "count": 1 }))
        .collect();
    let options = zero_options(&["dune".to_owned()], &resume, &genres);
    let count = |section| options.iter().filter(|option| option.section == section).count();
    assert_eq!(
        (
            count(OmniboxSection::Recent),
            count(OmniboxSection::Resume),
            count(OmniboxSection::Genres)
        ),
        (1, 4, 12)
    );
}

#[test]
fn les_fleches_bouclent() {
    assert_eq!(step_index(-1, 1, 3), 0);
    assert_eq!(step_index(-1, -1, 3), 2);
    assert_eq!(step_index(2, 1, 3), 0);
    assert_eq!(step_index(0, -1, 3), 2);
    assert_eq!(step_index(0, 1, 0), -1);
}
