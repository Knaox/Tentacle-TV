//! Une demande que le bureau garde (`QueryKey`) a sa ligne au tableau de fraîcheur du moteur : sans elle, sa durée
//! serait celle d'un écran ordinaire, et aucun évènement ne la périmerait.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use tentacle_core::freshness::views::VIEWS;

/// Ce qui suit un de ces mots, entre guillemets, est le nom d'une demande.
const NAMING: [&str; 5] = [
    "QueryKey::new(",
    "read_as(",
    // Les pages dont une fonction pose le nom : `prepare::key("library.counts", …)`.
    " key(\"library.",
    "prepare::key(",
    "=> \"home.row",
];

fn named(source: &str, found: &mut BTreeSet<String>) {
    for word in NAMING {
        for (at, _) in source.match_indices(word) {
            let quote = word.find('"').unwrap_or(word.len());
            let rest = source[at + quote..].trim_start();
            if let Some((name, _)) = rest.strip_prefix('"').and_then(|rest| rest.split_once('"')) {
                found.insert(name.to_owned());
            }
        }
    }
}

fn walk(directory: &Path, found: &mut BTreeSet<String>) {
    for entry in fs::read_dir(directory).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && !path.to_string_lossy().contains("tests")
        {
            named(&fs::read_to_string(&path).unwrap(), found);
        }
    }
}

#[test]
fn every_kept_answer_has_its_line_in_the_table_and_no_line_is_left_over() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = BTreeSet::new();
    walk(crates, &mut found);
    // Les exemples écrits en commentaire.
    found.remove("library.cards");
    let table: BTreeSet<String> = VIEWS.iter().map(|view| view.name.to_owned()).collect();
    let missing: Vec<_> = found.difference(&table).collect();
    let unused: Vec<_> = table.difference(&found).collect();
    assert!(found.len() > 50, "les demandes du bureau ne se lisent plus : {found:?}");
    assert!(
        missing.is_empty(),
        "sans ligne dans `core/…/freshness/views.rs` : {missing:?}"
    );
    assert!(
        unused.is_empty(),
        "une ligne que plus aucune page n'emploie : {unused:?}"
    );
}
