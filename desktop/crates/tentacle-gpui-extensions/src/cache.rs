//! Le CACHE des vues, par ÉTAT : la dernière réponse de chaque (extension, route, état) reste
//! prête. Un onglet déjà vu, une page rouverte, un onglet survolé (`warm`) se montrent dans l'image
//! du clic ; le moteur relit derrière et remplace ce qui a changé. Borné (les plus anciennes
//! cèdent), vidé à chaque changement de session : jamais la vue d'un autre compte.
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Global};
use tentacle_client::ViewDocument;

use crate::ask::ViewAddress;

/// Les vues gardées (une vue de catalogue pèse quelques centaines de Kio au plus).
const CAPACITY: usize = 48;

#[derive(Default)]
struct ViewCache {
    views: HashMap<String, (Rc<ViewDocument>, Instant)>,
    order: VecDeque<String>,
}

impl Global for ViewCache {}

/// La clé d'une vue : son extension, sa route, son état trié (les clés d'un `BTreeMap` le sont).
pub fn key(address: &ViewAddress) -> String {
    key_of(&address.plugin_id, &address.path, &address.state)
}

pub fn key_of(plugin_id: &str, path: &str, state: &BTreeMap<String, String>) -> String {
    let mut key = format!("{plugin_id}\u{1}{path}");
    for (name, value) in state {
        // Une clé vide et une clé absente désignent la même vue (`q=` et pas de `q`).
        if !value.is_empty() {
            key.push('\u{1}');
            key.push_str(name);
            key.push('=');
            key.push_str(value);
        }
    }
    key
}

/// La vue gardée sous cette clé, et son âge.
pub fn read(cx: &App, key: &str) -> Option<(Rc<ViewDocument>, Duration)> {
    let cache = cx.try_global::<ViewCache>()?;
    let (view, at) = cache.views.get(key)?;
    Some((view.clone(), at.elapsed()))
}

/// Garde une vue lue. Elle est rangée sous la clé DEMANDÉE et sous celle de l'état qu'elle
/// déclare (une vue ouverte sans état dit son onglet par défaut : les deux la désignent).
pub fn write(cx: &mut App, asked: &ViewAddress, view: &Rc<ViewDocument>) {
    let declared = key_of(&asked.plugin_id, &asked.path, &view.state);
    let asked = key(asked);
    let cache = cx.default_global::<ViewCache>();
    for key in [asked, declared] {
        if cache
            .views
            .insert(key.clone(), (view.clone(), Instant::now()))
            .is_none()
        {
            cache.order.push_back(key);
        }
    }
    while cache.order.len() > CAPACITY {
        if let Some(oldest) = cache.order.pop_front() {
            cache.views.remove(&oldest);
        }
    }
}

/// Oublie tout (changement de session).
pub fn clear(cx: &mut App) {
    if cx.has_global::<ViewCache>() {
        cx.set_global(ViewCache::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn an_empty_value_and_a_missing_key_name_the_same_view() {
        assert_eq!(
            key_of("p", "/views/hub", &state(&[("q", ""), ("tab", "discover")])),
            key_of("p", "/views/hub", &state(&[("tab", "discover")]))
        );
        assert_ne!(
            key_of("p", "/views/hub", &state(&[("tab", "a")])),
            key_of("p", "/views/hub", &state(&[("tab", "b")]))
        );
        // Deux extensions, la même route : deux vues.
        assert_ne!(
            key_of("a", "/views/hub", &state(&[])),
            key_of("b", "/views/hub", &state(&[]))
        );
    }
}
