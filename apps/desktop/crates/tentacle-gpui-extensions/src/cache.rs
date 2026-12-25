//! Le CACHE des vues, par ÉTAT : la dernière réponse de chaque (extension, route, état) reste
//! prête. Un onglet déjà vu, une page rouverte, un onglet survolé (`warm`) se montrent dans l'image
//! du clic ; le moteur relit derrière et remplace ce qui a changé. Borné (les plus anciennes
//! cèdent), vidé à chaque changement de session : jamais la vue d'un autre compte.
//!
//! Sous lui, celles que l'APPAREIL a gardées (`viewKept`, par compte et par serveur) : une vue du lancement d'avant
//! revient de la même façon. Il retient aussi la FORME des vues d'une route : ce que son attente dessinera.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Global};
use tentacle_client::{ViewDocument, ViewNode, ViewWidth};
use tentacle_gpui_kit::engine;

use crate::ask::{self, ViewAddress};
use crate::seed;

/// Les vues gardées (une vue de catalogue pèse quelques centaines de Kio au plus).
const CAPACITY: usize = 48;

/// Une extension, et le chemin d'une de ses vues.
type Route = (String, String);
/// Une vue, et quand le serveur l'a dite (`None` : à un lancement d'avant).
type Known = (Rc<ViewDocument>, Option<Instant>);

#[derive(Default)]
struct ViewCache {
    views: HashMap<String, Known>,
    order: VecDeque<String>,
    shapes: HashMap<Route, Shape>,
    /// Les routes où mènent des cases à image de fond : des fiches, même jamais ouvertes.
    pictured: HashSet<Route>,
}

impl Global for ViewCache {}

impl ViewCache {
    fn view(&self, key: &str) -> Option<Rc<ViewDocument>> {
        self.views.get(key).map(|(view, _)| view.clone())
    }

    /// Range une vue sous ces clés ; les plus anciennes cèdent.
    fn put<const N: usize>(&mut self, keys: [String; N], view: &Rc<ViewDocument>, at: Option<Instant>) {
        for key in keys {
            if self.views.insert(key.clone(), (view.clone(), at)).is_none() {
                self.order.push_back(key);
            }
        }
        while self.order.len() > CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.views.remove(&oldest);
            }
        }
    }

    /// Retient la forme de cette vue, et les fiches où mènent ses cases.
    fn learn(&mut self, address: &ViewAddress, view: &ViewDocument) {
        self.shapes.insert(route_of(address), shape_of(view));
        let pictured = seed::pictured_routes(&view.body).into_iter();
        self.pictured
            .extend(pictured.map(|path| (address.plugin_id.clone(), path)));
    }

    fn shape(&self, address: &ViewAddress) -> Option<Shape> {
        let route = route_of(address);
        let expected = || {
            self.pictured.contains(&route).then_some(Shape {
                hero: true,
                ..Shape::default()
            })
        };
        self.shapes.get(&route).copied().or_else(expected)
    }

    fn forget(&mut self, key: &str) {
        self.views.remove(key);
        self.order.retain(|known| known != key);
    }
}

fn route_of(address: &ViewAddress) -> Route {
    (address.plugin_id.clone(), address.path.clone())
}

/// Ce que montrait la dernière vue d'une route : l'attente de la prochaine a la même forme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    pub width: Option<ViewWidth>,
    /// Elle s'ouvre sur un en-tête à fond d'image.
    pub hero: bool,
}

/// La forme de ce document. PUR, testé.
fn shape_of(view: &ViewDocument) -> Shape {
    let framed = matches!(view.body.first(), Some(ViewNode::Header { backdrop: Some(_), .. }));
    Shape {
        width: view.width,
        hero: framed && view.toolbar.is_empty(),
    }
}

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

/// L'âge de la vue gardée sous cette clé, si elle a été lue pendant cette séance.
pub fn age(cx: &App, key: &str) -> Option<Duration> {
    let (_, at) = cx.try_global::<ViewCache>()?.views.get(key)?;
    at.map(|at| at.elapsed())
}

/// La vue gardée à cette adresse : celle de la séance, sinon celle de l'appareil.
pub fn read(cx: &mut App, address: &ViewAddress) -> Option<Rc<ViewDocument>> {
    let key = key(address);
    if let Some(view) = cx.default_global::<ViewCache>().view(&key) {
        return Some(view);
    }
    if !engine::is_installed(cx) {
        return None;
    }
    let started = Instant::now();
    let view = Rc::new(ask::kept(&engine::client(cx), address)?);
    crate::trace::mark("kept", &address.path, &started.elapsed().as_micros().to_string());
    let cache = cx.default_global::<ViewCache>();
    cache.put([key], &view, None);
    cache.learn(address, &view);
    Some(view)
}

/// Garde une vue lue. Elle est rangée sous la clé DEMANDÉE et sous celle de l'état qu'elle
/// déclare (une vue ouverte sans état dit son onglet par défaut : les deux la désignent).
pub fn write(cx: &mut App, asked: &ViewAddress, view: &Rc<ViewDocument>) {
    let declared = key_of(&asked.plugin_id, &asked.path, &view.state);
    let cache = cx.default_global::<ViewCache>();
    cache.put([key(asked), declared], view, Some(Instant::now()));
    cache.learn(asked, view);
}

/// La forme de la dernière vue lue à cette route ; jamais lue, celle d'une fiche si des cases à image y mènent.
pub fn shape(cx: &App, address: &ViewAddress) -> Option<Shape> {
    cx.try_global::<ViewCache>()?.shape(address)
}

/// Oublie la vue de cette adresse : ce compte ne l'a plus.
pub fn forget(cx: &mut App, address: &ViewAddress) {
    cx.default_global::<ViewCache>().forget(&key(address));
}

/// Oublie tout (changement de session).
pub fn clear(cx: &mut App) {
    if cx.has_global::<ViewCache>() {
        cx.set_global(ViewCache::default());
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
