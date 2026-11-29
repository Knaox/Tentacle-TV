//! La DISPOSITION de la barre du haut (web large, bureau) — `navLayout.ts` et la lecture de
//! `usePinnedNav.ts` de l'ancien web, purs : l'ORDRE des destinations et celles qu'on a RETIRÉES
//! (`tentacle_nav_bar` : `{ order, hidden }`), et l'épinglage de Ma liste et Mes favoris
//! (`tentacle_pinned_nav` : `{ watchlist, favorites, … }`). Les clés et leurs champs traversent :
//! ils ne se renomment jamais.
//!
//! `hidden` est une liste d'EXCLUSION pour ce qui est dans la barre par défaut (l'accueil,
//! « Pour vous », les bibliothèques) : vide, tout y est — une bibliothèque créée demain y
//! apparaît d'elle-même. `order` est l'ordre CHOISI ; une destination qu'il ne connaît pas se
//! range à la suite, une clé qui ne correspond plus à rien s'ignore.

use serde_json::Value;

pub const NAV_BAR_KEY: &str = "tentacle_nav_bar";
pub const PINNED_NAV_KEY: &str = "tentacle_pinned_nav";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NavLayout {
    pub order: Vec<String>,
    pub hidden: Vec<String>,
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Lecture tolérante : un JSON abîmé vaut « rien de choisi » (`parseLayout`).
pub fn parse_layout(raw: Option<&str>) -> NavLayout {
    let Some(value) = raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok()) else {
        return NavLayout::default();
    };
    NavLayout {
        order: strings(value.get("order")),
        hidden: strings(value.get("hidden")),
    }
}

/// L'écriture, mêmes champs.
pub fn layout_json(layout: &NavLayout) -> String {
    serde_json::json!({ "order": layout.order, "hidden": layout.hidden }).to_string()
}

/// Les clés dans l'ordre choisi ; les inconnues suivent, dans leur ordre par défaut (`applyOrder`).
pub fn apply_order(keys: &[String], order: &[String]) -> Vec<String> {
    if order.is_empty() {
        return keys.to_vec();
    }
    let rank = |key: &String| order.iter().position(|known| known == key);
    let mut known: Vec<&String> = keys.iter().filter(|key| rank(key).is_some()).collect();
    known.sort_by_key(|key| rank(key));
    let fresh = keys.iter().filter(|key| rank(key).is_none());
    known.into_iter().chain(fresh).cloned().collect()
}

/// L'ordre complet : les épinglées d'abord, dans l'ordre voulu, les autres ensuite (`reorderPinned`).
pub fn reorder_pinned(all: &[String], pinned_in_order: &[String]) -> Vec<String> {
    let rest = all.iter().filter(|key| !pinned_in_order.contains(key)).cloned();
    pinned_in_order.iter().cloned().chain(rest).collect()
}

/// Épingler : la destination rejoint la FIN de la barre (`appendPinned`).
pub fn append_pinned(all: &[String], pinned: &[String], key: &str) -> Vec<String> {
    let mut next: Vec<String> = pinned.iter().filter(|known| *known != key).cloned().collect();
    next.push(key.to_owned());
    reorder_pinned(all, &next)
}

/// Retire ou rend une destination affichée par défaut (`withHidden`).
pub fn with_hidden(hidden: &[String], key: &str, hide: bool) -> Vec<String> {
    let mut rest: Vec<String> = hidden.iter().filter(|known| *known != key).cloned().collect();
    if hide {
        rest.push(key.to_owned());
    }
    rest
}

/// L'épinglage de Ma liste et Mes favoris, lu dans `tentacle_pinned_nav` (le reste du document
/// — bibliothèques d'avant, extensions — est gardé tel quel à l'écriture).
pub fn pinned_list(raw: Option<&str>, key: &str) -> bool {
    raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .and_then(|value| value.get(key).and_then(Value::as_bool))
        .unwrap_or(false)
}

/// Le document `tentacle_pinned_nav` avec `key` posé à `on`, le reste gardé.
pub fn with_pinned_list(raw: Option<&str>, key: &str, on: bool) -> String {
    let mut value = raw
        .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    value[key] = Value::from(on);
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|key| (*key).to_owned()).collect()
    }

    #[test]
    fn la_disposition_se_lit_avec_tolerance() {
        assert_eq!(parse_layout(None), NavLayout::default());
        assert_eq!(parse_layout(Some("{abîmé")), NavLayout::default());
        let read = parse_layout(Some(r#"{"order":["b","a",3],"hidden":["c"]}"#));
        assert_eq!((read.order, read.hidden), (keys(&["b", "a"]), keys(&["c"])));
    }

    #[test]
    fn l_ordre_choisi_puis_les_nouvelles() {
        let all = keys(&["home", "lib-a", "lib-b", "lib-new"]);
        assert_eq!(
            apply_order(&all, &keys(&["lib-b", "home", "gone"])),
            keys(&["lib-b", "home", "lib-a", "lib-new"])
        );
        assert_eq!(apply_order(&all, &[]), all);
    }

    #[test]
    fn epingler_range_au_bout_de_la_barre() {
        let all = keys(&["home", "watchlist", "lib-a", "lib-b"]);
        let pinned = keys(&["home", "lib-a", "lib-b"]);
        assert_eq!(
            append_pinned(&all, &pinned, "watchlist"),
            keys(&["home", "lib-a", "lib-b", "watchlist"])
        );
    }

    #[test]
    fn retirer_et_rendre() {
        assert_eq!(with_hidden(&keys(&["a"]), "b", true), keys(&["a", "b"]));
        assert_eq!(with_hidden(&keys(&["a", "b"]), "a", false), keys(&["b"]));
    }

    #[test]
    fn l_epinglage_des_listes_garde_le_reste_du_document() {
        let raw = r#"{"libraries":["x"],"watchlist":false,"pluginsUnpinned":["p:/a"]}"#;
        assert!(!pinned_list(Some(raw), "watchlist"));
        let written = with_pinned_list(Some(raw), "watchlist", true);
        assert!(pinned_list(Some(&written), "watchlist"));
        assert!(written.contains("pluginsUnpinned"));
    }
}
