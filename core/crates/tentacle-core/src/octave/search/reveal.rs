//! QUAND les résultats se montrent, et dans quel ordre ils RESTENT (`revealModel.ts`, `stableOrder.ts`). PUR.
//!
//! - tout ARRIVE ENSEMBLE : la bibliothèque, la page SÛRE de l'extension (jamais un classement provisoire) et les pochettes
//!   des premières rangées, que l'écran prépare ;
//! - si l'extension tarde (`REVEAL_CAP_MS`), la bibliothèque part seule et la section de l'extension garde sa place ;
//! - une pochette en retard ne retient pas les résultats (`ART_BUDGET_MS`) ;
//! - une rangée montrée garde sa place, et se met à jour sur place : la suite s'ajoute dessous.

use std::collections::HashMap;

use serde_json::Value;

pub(super) const REVEAL_CAP_MS: u64 = 1_500;
pub(super) const ART_BUDGET_MS: u32 = 250;
/// Les titres que chaque section montre : leurs pochettes sont toutes attendues.
const LIBRARY_TRACKS_SHOWN: usize = 8;
const EXTERNAL_TRACKS_SHOWN: usize = 10;
/// Les cartes dont la pochette est attendue, sous les titres.
const ART_FIRST_CARDS: usize = 6;

/// Une section : ce qui est prêt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Ready {
    pub library: bool,
    /// Pas d'extension, sa page sûre, ou sa recherche finie (même vide).
    pub external: bool,
    /// L'extension tarde.
    pub late: bool,
}

/// `(la bibliothèque, l'extension)` : ensemble ; la bibliothèque seule si l'extension tarde ; jamais l'extension devant elle.
pub(super) fn decision(ready: Ready) -> (bool, bool) {
    let library = ready.library && (ready.external || ready.late);
    (library, library && ready.external)
}

fn list<'a>(lists: &'a Value, name: &str) -> &'a [Value] {
    lists[name].as_array().map_or(&[], Vec::as_slice)
}

fn image(item: &Value) -> Option<String> {
    let url = item["artworkUrl"].as_str().or_else(|| item["imageUrl"].as_str());
    url.filter(|url| !url.is_empty()).map(str::to_owned)
}

fn images<'a>(items: impl IntoIterator<Item = &'a Value>, out: &mut Vec<String>) {
    for url in items.into_iter().filter_map(image) {
        if !out.contains(&url) {
            out.push(url);
        }
    }
}

/// Les pochettes attendues avant de montrer la bibliothèque.
pub(super) fn library_art(library: &Value) -> Vec<String> {
    let mut out = Vec::new();
    images(list(library, "tracks").iter().take(LIBRARY_TRACKS_SHOWN), &mut out);
    let cards = ["albums", "artists"].iter().flat_map(|name| list(library, name));
    images(cards.take(ART_FIRST_CARDS), &mut out);
    out
}

/// Celles de l'extension, son meilleur résultat d'abord.
pub(super) fn external_art(lists: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let top = &lists["top"];
    if let Some(kind) = top["kind"].as_str() {
        images([&top[kind]], &mut out);
        images(list(top, "tracks"), &mut out);
    }
    images(list(lists, "tracks").iter().take(EXTERNAL_TRACKS_SHOWN), &mut out);
    let cards = ["albums", "artists", "playlists"]
        .iter()
        .flat_map(|name| list(lists, name));
    images(cards.take(ART_FIRST_CARDS), &mut out);
    out
}

/// Celles d'une sorte demandée seule : ses cartes remplissent l'écran.
pub(super) fn kind_art(lists: &Value) -> Vec<String> {
    let mut out = Vec::new();
    images(list(lists, "tracks").iter().take(EXTERNAL_TRACKS_SHOWN), &mut out);
    let cards = ["albums", "artists", "playlists"]
        .iter()
        .flat_map(|name| list(lists, name));
    images(cards.take(ART_FIRST_CARDS * 2), &mut out);
    out
}

/// Ce qui distingue une rangée : sa clé, ou l'élément Jellyfin d'une playlist de la bibliothèque.
fn name_of(item: &Value) -> Option<&str> {
    item["key"].as_str().or_else(|| item["jellyfinId"].as_str())
}

/// Les rangées montrées gardent leur ordre, dans leur dernière version ; `grows` : les nouvelles s'ajoutent en bas.
fn settle_list(shown: &[Value], next: &[Value], grows: bool) -> Vec<Value> {
    let fresh: HashMap<&str, &Value> = next.iter().filter_map(|item| Some((name_of(item)?, item))).collect();
    let mut out: Vec<Value> = shown
        .iter()
        .map(|item| {
            name_of(item)
                .and_then(|name| fresh.get(name).copied())
                .unwrap_or(item)
                .clone()
        })
        .collect();
    if grows {
        let known = |item: &Value| shown.iter().any(|one| name_of(one) == name_of(item));
        out.extend(next.iter().filter(|item| !known(item)).cloned());
    }
    out
}

/// Une section montrée, révisée sans rien déplacer. Son meilleur résultat est figé.
pub(super) fn settle(shown: &Value, next: &Value, grows: bool) -> Value {
    let mut out = shown.clone();
    for name in ["tracks", "albums", "artists", "playlists"] {
        out[name] = Value::Array(settle_list(list(shown, name), list(next, name), grows));
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn everything_comes_together_and_the_library_does_not_wait_for_long() {
        let ready = |library, external, late| {
            decision(Ready {
                library,
                external,
                late,
            })
        };
        assert_eq!(ready(true, true, false), (true, true));
        assert_eq!(ready(true, false, false), (false, false));
        assert_eq!(ready(true, false, true), (true, false));
        assert_eq!(ready(false, true, true), (false, false), "jamais l'extension devant");
    }

    #[test]
    fn a_shown_row_keeps_its_place_and_the_rest_comes_below() {
        let of = |keys: &[(&str, u32)]| -> Value {
            let tracks: Vec<Value> = keys.iter().map(|(key, at)| json!({ "key": key, "at": at })).collect();
            json!({ "top": { "kind": "track" }, "tracks": tracks, "playlists": [{ "jellyfinId": "p" }] })
        };
        let shown = of(&[("a", 1), ("b", 1)]);
        let next = of(&[("c", 2), ("b", 2)]);
        let grown = settle(&shown, &next, true);
        assert_eq!(
            grown["tracks"],
            json!([{ "key": "a", "at": 1 }, { "key": "b", "at": 2 }, { "key": "c", "at": 2 }])
        );
        assert_eq!(grown["playlists"].as_array().unwrap().len(), 1);
        assert_eq!(settle(&shown, &next, false)["tracks"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn only_the_covers_seen_first_are_waited_for() {
        let tracks: Vec<Value> = (0..12).map(|at| json!({ "artworkUrl": format!("/t{at}") })).collect();
        let library =
            json!({ "tracks": tracks, "albums": [{ "artworkUrl": "/t0" }], "artists": [{ "imageUrl": "/ar" }] });
        let art = library_art(&library);
        assert_eq!(art.len(), 9);
        assert_eq!(art.last().unwrap(), "/ar");
        let external = json!({ "top": { "kind": "artist", "artist": { "imageUrl": "/top" }, "tracks": [{ "artworkUrl": "/x" }] } });
        assert_eq!(external_art(&external), ["/top", "/x"]);
    }
}
