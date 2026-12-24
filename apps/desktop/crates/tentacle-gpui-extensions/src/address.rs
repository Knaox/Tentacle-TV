//! L'ADRESSE d'une page qu'un geste empile : la route de la page d'où elle part, la vue demandée dans `~view`, son
//! état dans le reste de la requête. Une page empilée est ainsi une page de l'app comme une autre — son retour, sa
//! hauteur et son état sont ceux de l'historique.
use std::collections::BTreeMap;

use gpui::App;
use tentacle_gpui_kit::route::{self, Route};

use crate::ask::ViewAddress;
use crate::registry;

/// La clé de la vue empilée ; un état de vue ne porte jamais ce nom (`~` n'est pas une clé du contrat).
const VIEW: &str = "~view";

/// Une route de vue bien formée (le même gabarit que le contrat ; le moteur la relit et la borne). PUR, testé.
fn is_view(path: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '/');
    path.len() > 1 && path.len() <= 101 && path.starts_with('/') && !path.contains("//") && path.chars().all(allowed)
}

/// La vue qu'une adresse montre : celle de son entrée, ou la vue empilée ; `true` : empilée. PUR, testé.
pub(crate) fn read(route: &Route, entry: &str) -> (String, BTreeMap<String, String>, bool) {
    let mut state: BTreeMap<String, String> = route.query.iter().cloned().collect();
    match state.remove(VIEW).filter(|path| is_view(path)) {
        Some(path) => (path, state, true),
        None => (entry.to_owned(), state, false),
    }
}

/// Va à la page de cette vue, depuis la page affichée.
pub(crate) fn go(address: &ViewAddress, cx: &mut App) {
    let path = route::current(cx).path;
    let mut query: Vec<(String, String)> = address
        .state
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    // La vue de l'entrée elle-même, dans un autre état : pas besoin de la nommer.
    if registry::entry_view(&path, cx).as_deref() != Some(address.path.as_str()) {
        query.insert(0, (VIEW.to_owned(), address.path.clone()));
    }
    route::navigate(
        Route {
            path,
            query,
            hash: String::new(),
        },
        cx,
    );
}

#[cfg(test)]
mod tests {
    use super::{is_view, read};
    use tentacle_gpui_kit::route::Route;

    #[test]
    fn an_address_names_the_entry_or_the_view_it_stacks() {
        let entry = read(&Route::parse("/films?tab=list"), "/views/home");
        assert_eq!((entry.0.as_str(), entry.2), ("/views/home", false));
        assert_eq!(entry.1.get("tab").map(String::as_str), Some("list"));
        let stacked = read(&Route::parse("/films?~view=/views/person&id=7"), "/views/home");
        assert_eq!((stacked.0.as_str(), stacked.2), ("/views/person", true));
        assert_eq!(stacked.1.len(), 1);
        // Une vue mal formée n'est pas suivie : la page de l'entrée se montre.
        assert!(!read(&Route::parse("/films?~view=//ailleurs"), "/views/home").2);
        assert!(!is_view("https://x") && !is_view("/") && !is_view("/a?b") && is_view("/views/a_b-c"));
    }
}
