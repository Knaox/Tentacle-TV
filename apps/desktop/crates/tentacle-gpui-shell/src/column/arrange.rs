//! L'ORDRE de la colonne, tel que l'utilisateur l'a rangé. PUR, testé.
//!
//! Le moteur garde UNE liste (`tentacle_nav_bar` : `order`), celle de l'ancien web : l'accueil, les listes,
//! les bibliothèques et les pages des extensions (`plugin-<extension>:<chemin>`) mêlés comme on les a mis.
//! La colonne la suit à la lettre. Ses intertitres ne sont qu'un habit : ils paraissent tant que l'ordre
//! tient chaque genre ensemble, et s'effacent dès qu'il les mêle. Ranger d'abord par genre jetterait en
//! silence le choix de l'utilisateur (la panne du 24/12 : une bibliothèque montée au-dessus de l'accueil
//! ne bougeait pas).
use serde_json::Value;

/// Le document du moteur (`library/nav_bar/rules.rs` : `NAV_BAR_KEY`). Jamais renommée.
pub(super) const ORDER_KEY: &str = "tentacle_nav_bar";
/// Le préfixe d'une page d'extension dans cet ordre (`useNavDestinations.ts`).
const PAGE: &str = "plugin-";

/// La clé d'une page d'extension dans l'ordre de la colonne.
pub(crate) fn page_key(key: &str) -> String {
    format!("{PAGE}{key}")
}

/// La page que cette clé désigne, si c'en est une.
pub(crate) fn page_of(key: &str) -> Option<&str> {
    key.strip_prefix(PAGE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// L'accueil, « Pour vous », Ma liste, Mes favoris.
    Place,
    Library,
    Page,
}

pub(crate) fn kind_of(key: &str) -> Kind {
    if key.starts_with("lib-") {
        Kind::Library
    } else if page_of(key).is_some() {
        Kind::Page
    } else {
        Kind::Place
    }
}

/// L'ordre gardé ; un document abîmé vaut « rien de choisi » (`parseLayout`).
pub(super) fn chosen(raw: Option<&str>) -> Vec<String> {
    let document = raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok());
    let order = document.as_ref().and_then(|document| document.get("order")?.as_array());
    let keys = order.into_iter().flatten().filter_map(Value::as_str);
    keys.map(str::to_owned).collect()
}

/// Range `key` après la dernière de son genre : une bibliothèque créée depuis, ou remise dans la colonne,
/// rejoint les autres. Sans autre de son genre : les places en tête, les bibliothèques avant les pages.
pub(crate) fn join(keys: &mut Vec<String>, key: &str) {
    let kind = kind_of(key);
    let last = keys.iter().rposition(|known| kind_of(known) == kind).map(|at| at + 1);
    let at = last.unwrap_or_else(|| match kind {
        Kind::Place => 0,
        Kind::Library => keys
            .iter()
            .position(|known| kind_of(known) == Kind::Page)
            .unwrap_or(keys.len()),
        Kind::Page => keys.len(),
    });
    keys.insert(at, key.to_owned());
}

/// Ce que la colonne montre, dans l'ordre choisi : les destinations du moteur et les pages des extensions.
pub(crate) fn arranged(bar: &[String], pages: &[String], order: &[String]) -> Vec<String> {
    let shown = || bar.iter().chain(pages);
    let mut keys: Vec<String> = Vec::new();
    for key in order {
        if shown().any(|known| known == key) && !keys.contains(key) {
            keys.push(key.clone());
        }
    }
    for key in shown() {
        if !keys.contains(key) {
            join(&mut keys, key);
        }
    }
    keys
}

/// Un groupe de lignes et son genre ; `None` : la liste d'un seul tenant, sans intertitre.
pub(crate) type Group = (Option<Kind>, Vec<String>);

/// Les groupes de la colonne, qui se lisent TOUJOURS dans l'ordre des clés.
pub(crate) fn groups(keys: &[String]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for key in keys {
        let kind = Some(kind_of(key));
        match groups.last_mut() {
            Some((known, run)) if *known == kind => run.push(key.clone()),
            _ => groups.push((kind, vec![key.clone()])),
        }
    }
    let split = |kind| groups.iter().filter(|(known, _)| *known == Some(kind)).count() > 1;
    if split(Kind::Library) || split(Kind::Page) {
        return vec![(None, keys.to_vec())];
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &str) -> Vec<String> {
        list.split_whitespace().map(str::to_owned).collect()
    }

    const BAR: &str = "home recommendations watchlist favorites lib-a lib-b";
    const PAGES: &str = "plugin-x:/x";

    /// Ce que l'œil lit, de haut en bas.
    fn read(order: &str) -> Vec<String> {
        let shown = arranged(&keys(BAR), &keys(PAGES), &keys(order));
        groups(&shown).into_iter().flat_map(|(_, run)| run).collect()
    }

    #[test]
    fn whatever_the_order_the_column_reads_it_to_the_letter() {
        // LA panne du 24/12 : rangée par genre, la colonne perdait tout ordre qui les mêle.
        for order in [
            "lib-a home recommendations watchlist favorites lib-b plugin-x:/x",
            "home lib-a lib-b recommendations watchlist favorites plugin-x:/x",
            "plugin-x:/x home lib-b recommendations lib-a favorites watchlist",
            "lib-b lib-a favorites watchlist recommendations home plugin-x:/x",
        ] {
            assert_eq!(read(order), keys(order), "{order}");
        }
    }

    #[test]
    fn every_place_an_entry_can_be_dropped_at_is_the_place_it_takes() {
        let start = read("");
        for from in 0..start.len() {
            for to in 0..start.len() {
                let mut order = start.clone();
                let key = order.remove(from);
                order.insert(to, key.clone());
                assert_eq!(read(&order.join(" ")), order, "{key} posée en {to}");
            }
        }
    }

    #[test]
    fn untouched_the_column_keeps_its_three_groups() {
        let shown = arranged(&keys(BAR), &keys(PAGES), &[]);
        let titles: Vec<_> = groups(&shown).iter().map(|(kind, _)| *kind).collect();
        assert_eq!(titles, [Some(Kind::Place), Some(Kind::Library), Some(Kind::Page)]);
        assert_eq!(shown, keys(&format!("{BAR} {PAGES}")));
    }

    #[test]
    fn a_mixed_order_is_one_plain_list_and_a_kept_one_has_its_groups() {
        assert_eq!(groups(&keys("lib-a home lib-b")), [(None, keys("lib-a home lib-b"))]);
        // Les listes sous les bibliothèques : chaque genre titré reste d'un seul tenant.
        let below = groups(&keys("home lib-a lib-b watchlist plugin-x:/x"));
        assert_eq!(below.len(), 4);
        assert_eq!(below[1], (Some(Kind::Library), keys("lib-a lib-b")));
    }

    #[test]
    fn a_new_library_joins_the_others_and_a_gone_one_is_ignored() {
        let shown = arranged(
            &keys("home lib-a lib-new"),
            &keys(PAGES),
            &keys("lib-a home gone plugin-x:/x"),
        );
        assert_eq!(shown, keys("lib-a lib-new home plugin-x:/x"));
    }

    #[test]
    fn the_kept_order_is_the_one_of_the_app_before() {
        let raw = r#"{"order":["lib-a","home","plugin-x:/x",3],"hidden":["lib-b"]}"#;
        assert_eq!(chosen(Some(raw)), keys("lib-a home plugin-x:/x"));
        assert!(chosen(Some("{abîmé")).is_empty() && chosen(None).is_empty());
        assert_eq!(page_of(&page_key("x:/x")), Some("x:/x"));
    }
}
