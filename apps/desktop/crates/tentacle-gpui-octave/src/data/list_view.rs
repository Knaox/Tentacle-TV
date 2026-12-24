//! L'ordre d'une liste affichée (une playlist, « Titres likés ») — `useListOrder` : la préférence du COMPTE (tri,
//! sens, ordre personnalisé), lue et écrite par le moteur (`listPrefs`, `saveListPrefs`), la recherche et le filtre
//! de l'écran, et ce que la règle du moteur (`listView`) en tire : les rangs montrés, les filtres utiles, les tris
//! offerts, pourquoi le glisser n'est pas possible. Seulement avec `octave.listOrder` ; sans : la liste telle quelle.
//! Un tri part par la file d'envoi de l'appareil (`order_outbox.rs`) : sans réseau, il attend et se rejoue.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use gpui::{App, Global};
use serde_json::{Value, json};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::engine;

use super::models::Track;
use super::{door, music};

/// Les tris qui partent dans le sens décroissant (`defaultDirection`).
const DESC_FIRST: [&str; 4] = ["added", "year", "plays", "lastPlayed"];

#[derive(Default)]
struct Lists {
    prefs: HashMap<String, Prefs>,
    loading: HashSet<String>,
    /// La recherche et le filtre de l'écran, par liste.
    screens: HashMap<String, (String, String)>,
    /// La dernière réponse de la règle, avec l'empreinte de ce qu'on lui a demandé.
    views: HashMap<String, (u64, Rc<Value>)>,
    asked: HashSet<String>,
}

impl Global for Lists {}

impl Lists {
    fn keep_prefs(&mut self, key: &str, prefs: Value) {
        let mut hasher = DefaultHasher::new();
        prefs.to_string().hash(&mut hasher);
        let print = hasher.finish();
        self.prefs.insert(
            key.to_owned(),
            Prefs {
                value: prefs.into(),
                print,
            },
        );
    }
}

/// La préférence d'une liste, partagée, et son empreinte (l'ordre personnalisé nomme chaque titre).
#[derive(Clone)]
struct Prefs {
    value: Rc<Value>,
    print: u64,
}

/// Les rangées d'une liste pour la règle (`row`), et l'empreinte de leurs clés : bâties quand la liste change.
#[derive(Default)]
pub struct Rows {
    values: Vec<Value>,
    print: u64,
}

impl Rows {
    pub fn len(&self) -> usize {
        self.values.len()
    }
}

impl FromIterator<Value> for Rows {
    fn from_iter<T: IntoIterator<Item = Value>>(rows: T) -> Self {
        let values: Vec<Value> = rows.into_iter().collect();
        let mut hasher = DefaultHasher::new();
        for row in &values {
            row["key"].as_str().unwrap_or("").hash(&mut hasher);
        }
        Self {
            print: hasher.finish(),
            values,
        }
    }
}

/// Le serveur sait l'ordre des listes (`music.listOrder`).
pub fn capable(cx: &App) -> bool {
    tentacle_gpui_kit::cards::shared::feature_available(cx, "octave.listOrder")
}

pub fn default_direction(sort: &str) -> &'static str {
    if DESC_FIRST.contains(&sort) { "desc" } else { "asc" }
}

/// La préférence du compte pour cette liste ; rien tant qu'elle n'est pas lue.
pub fn prefs(key: &str, cx: &mut App) -> Option<Rc<Value>> {
    printed_prefs(key, cx).map(|prefs| prefs.value)
}

fn printed_prefs(key: &str, cx: &mut App) -> Option<Prefs> {
    let known = cx.default_global::<Lists>().prefs.get(key).cloned();
    if known.is_none() {
        load(key, cx);
    }
    known
}

/// Relire la préférence (la vérité fusionnée du serveur, après un envoi) : l'écran garde la sienne d'ici là.
pub fn reload(key: &str, cx: &mut App) {
    load(key, cx);
}

fn load(key: &str, cx: &mut App) {
    if !cx.default_global::<Lists>().loading.insert(key.to_owned()) {
        return;
    }
    let (client, key) = (engine::client(cx), key.to_owned());
    cx.spawn(async move |cx| {
        let remote = music::music(&client, MusicCall::ListPrefs { key: key.clone() })
            .await
            .ok();
        let told = door::ask(&client, json!({ "type": "listPrefs", "key": key, "value": remote }))
            .await
            .ok();
        let prefs = told
            .as_ref()
            .and_then(|told| {
                told.get("parsed")
                    .filter(|parsed| !parsed.is_null())
                    .or_else(|| told.get("defaults"))
            })
            .filter(|prefs| !prefs.is_null())
            .cloned()
            // Rien de lisible : l'ordre naturel (jamais une liste qui attend pour toujours).
            .unwrap_or_else(|| json!({ "sort": "custom", "direction": "asc", "custom": null }));
        cx.update(|cx| {
            let state = cx.default_global::<Lists>();
            state.loading.remove(&key);
            state.keep_prefs(&key, prefs);
            crate::components::fade::poke(cx);
        });
    })
    .detach();
}

/// Choisir un tri : la préférence change aussitôt à l'écran, puis part au serveur par la file d'envoi.
pub fn sort(key: &str, sort: &str, direction: &str, cx: &mut App) {
    let Some(prefs) = prefs(key, cx) else { return };
    let mut prefs = Value::clone(&prefs);
    prefs["sort"] = json!(sort);
    prefs["direction"] = json!(direction);
    cx.default_global::<Lists>().keep_prefs(key, prefs.clone());
    crate::components::fade::poke(cx);
    // Par la file d'envoi de l'appareil : sans réseau, le tri attend et se rejoue au retour (`order_outbox`).
    let write = json!({ "kind": "listPrefs", "key": key, "prefs": prefs });
    super::order_outbox::send(write, cx);
}

/// Un glisser (`prefsAfterMove`) : le tri passe à « Personnalisé », l'ordre glissé ; aussitôt à l'écran, puis au
/// serveur par la file d'envoi (`base` : l'ordre montré avant, ce que la fusion lit au rejeu).
pub fn moved_to_custom(key: &str, keys: &[String], base: &[String], cx: &mut App) {
    let Some(prefs) = prefs(key, cx) else { return };
    let mut prefs = Value::clone(&prefs);
    let mut seen = std::collections::HashSet::new();
    let custom: Vec<Value> = keys
        .iter()
        .filter(|key| seen.insert(key.as_str()))
        .map(|key| json!({ "k": key }))
        .collect();
    prefs["sort"] = json!("custom");
    prefs["custom"] = Value::Array(custom);
    cx.default_global::<Lists>().keep_prefs(key, prefs.clone());
    crate::components::fade::poke(cx);
    let write = json!({ "kind": "listPrefs", "key": key, "prefs": prefs, "base": base });
    super::order_outbox::send(write, cx);
}

/// La recherche et le filtre de l'écran.
pub fn screen(key: &str, cx: &App) -> (String, String) {
    cx.try_global::<Lists>()
        .and_then(|state| state.screens.get(key).cloned())
        .unwrap_or_else(|| (String::new(), "all".to_owned()))
}

pub fn set_query(key: &str, query: String, cx: &mut App) {
    let (_, filter) = screen(key, cx);
    cx.default_global::<Lists>()
        .screens
        .insert(key.to_owned(), (query, filter));
    crate::components::fade::poke(cx);
}

pub fn set_filter(key: &str, filter: &str, cx: &mut App) {
    let (query, _) = screen(key, cx);
    cx.default_global::<Lists>()
        .screens
        .insert(key.to_owned(), (query, filter.to_owned()));
    crate::components::fade::poke(cx);
}

/// « Tout afficher » : ni recherche ni filtre.
pub fn reset(key: &str, cx: &mut App) {
    cx.default_global::<Lists>().screens.remove(key);
    crate::components::fade::poke(cx);
}

/// Une rangée pour la règle (`ListViewRow` : le sujet du tri, tous les artistes, la bibliothèque).
pub fn row(track: &Track, stats: Option<&Value>) -> Value {
    let artists: Vec<&str> = track.artists.iter().map(|artist| artist.name.as_str()).collect();
    json!({ "key": track.key, "title": track.title, "artist": artists.first().copied().unwrap_or(""),
        "album": track.album.as_ref().map(|album| album.title.as_str()).unwrap_or(""),
        "disc": track.disc_number, "track": track.track_number, "durationMs": track.duration_ms,
        "year": track.raw.get("year").filter(|year| !year.is_null()),
        "recording": track.raw.pointer("/mbids/recording").filter(|mbid| !mbid.is_null()),
        "stats": stats.filter(|stats| !stats.is_null()), "artists": artists,
        "library": track.availability == "library" })
}

/// Ce que la règle montre de ces rangées (`ListViewTold` : `order`, `filters`, `filter`, `block`, `sorts`). La
/// réponse d'avant se garde le temps d'une frappe ; ses rangs sont à borner par la longueur de la liste. La même
/// réponse rend la même `Rc` : ce qu'on en tire se garde avec elle.
pub fn view(key: &str, rows: &Rows, shared: bool, cx: &mut App) -> Option<Rc<Value>> {
    let prefs = printed_prefs(key, cx)?;
    let (query, filter) = screen(key, cx);
    let mut hasher = DefaultHasher::new();
    (rows.print, prefs.print, &query, &filter, shared).hash(&mut hasher);
    let print = hasher.finish();
    let state = cx.default_global::<Lists>();
    let cached = state.views.get(key).cloned();
    if cached.as_ref().is_none_or(|(of, _)| *of != print) && state.asked.insert(key.to_owned()) {
        let mut ask = json!({ "type": "listView", "rows": rows.values, "prefs": *prefs.value, "query": query,
            "filter": filter });
        if shared {
            ask["newcomers"] = json!("end");
        }
        let (client, key) = (engine::client(cx), key.to_owned());
        cx.spawn(async move |cx| {
            let told = door::ask(&client, ask).await.ok();
            cx.update(|cx| {
                let state = cx.default_global::<Lists>();
                state.asked.remove(&key);
                if let Some(told) = told {
                    state.views.insert(key, (print, told.into()));
                }
                crate::components::fade::poke(cx);
            });
        })
        .detach();
    }
    cached.map(|(_, told)| told)
}

/// Les rangs montrés (bornés par la liste : une réponse d'avant peut en compter plus).
pub fn order(told: &Value, len: usize) -> Vec<usize> {
    told["order"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|at| at.as_u64().map(|at| at as usize))
        .filter(|at| *at < len)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_print_of_the_rows_is_the_print_of_their_keys_in_order() {
        let rows = |keys: &[&str]| -> Rows { keys.iter().map(|key| json!({ "key": key, "title": "x" })).collect() };
        assert_eq!(rows(&["a", "b"]).print, rows(&["a", "b"]).print);
        assert_ne!(rows(&["a", "b"]).print, rows(&["b", "a"]).print);
        assert_ne!(rows(&["a", "b"]).print, rows(&["a", "b", "c"]).print);
        assert_eq!(rows(&["a", "b"]).len(), 2);
    }

    #[test]
    fn an_order_dragged_by_hand_changes_the_print_of_the_prefs() {
        let mut lists = Lists::default();
        lists.keep_prefs(
            "liked",
            json!({ "sort": "custom", "custom": [{ "k": "a" }, { "k": "b" }] }),
        );
        let before = lists.prefs["liked"].print;
        lists.keep_prefs(
            "liked",
            json!({ "sort": "custom", "custom": [{ "k": "b" }, { "k": "a" }] }),
        );
        assert_ne!(lists.prefs["liked"].print, before);
    }
}
