//! Les FAVORIS de la bibliothèque (albums, artistes, playlists) et l'ORDRE
//! PERSONNEL de chaque rubrique — `music/musicLibraryShelves.ts` (contrat,
//! capacité `music.libraryFavorites`) et `octave/lists/libraryShelves.ts` ;
//! plus la place d'un ajout à une playlist (`lists/addPlace.ts`).
//!
//! Les favoris en tête (« Vos favoris »), dans l'ordre personnel du compte,
//! puis le reste. Un favori que l'ordre ne connaît pas encore arrive EN TÊTE.
//! Le drapeau `favorite` d'un élément de la liste (patché à chaque geste) est
//! plus frais que la liste des favoris du serveur : il l'emporte.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::octave::js;

pub const MUSIC_SHELF_SECTIONS: [&str; 3] = ["albums", "artists", "playlists"];
/// Au-delà, l'ordre est refusé.
pub const MUSIC_SHELF_ORDER_MAX: usize = 5_000;

/// La clé d'un élément dans sa rubrique : `jf:<id>` (bibliothèque, sans tirets,
/// en minuscules) ou `ext:<extension>:<id>` — jamais une position.
pub fn shelf_key_of(item: &Value) -> String {
    if let Some(id) = js::text(item.get("jellyfinId")).filter(|id| !id.is_empty()) {
        return format!("jf:{}", id.replace('-', "").to_lowercase());
    }
    if let Some(external) = js::present(item.get("external")).filter(|external| js::truthy(Some(external))) {
        let part = |name: &str| js::text(external.get(name)).unwrap_or("undefined").to_owned();
        return format!("ext:{}:{}", part("pluginId"), part("id"));
    }
    js::text(item.get("key")).unwrap_or("").to_owned()
}

/// La clé d'une playlist d'une rubrique (`{ kind, playlist }`).
pub fn shelf_playlist_key(entry: &Value) -> String {
    let playlist = entry.get("playlist").unwrap_or(&Value::Null);
    if js::text(entry.get("kind")) == Some("library") {
        return shelf_key_of(&serde_json::json!({ "jellyfinId": playlist.get("jellyfinId") }));
    }
    shelf_key_of(&serde_json::json!({ "jellyfinId": null, "external": playlist.get("external") }))
}

pub fn parse_shelf_section(raw: &Value) -> Option<&'static str> {
    MUSIC_SHELF_SECTIONS
        .into_iter()
        .find(|section| Some(*section) == raw.as_str())
}

/// L'ordre reçu ; `None` s'il est mal formé. Une clé en double ne compte qu'une fois.
pub fn parse_shelf_order(value: &Value) -> Option<Vec<String>> {
    // Un objet OU une liste : les deux sont des « object » ; seule `keys` compte.
    let keys = match value {
        Value::Object(fields) => fields.get("keys")?,
        _ => return None,
    }
    .as_array()
    .filter(|keys| keys.len() <= MUSIC_SHELF_ORDER_MAX)?;
    let mut out: Vec<String> = Vec::with_capacity(keys.len());
    let mut seen: HashSet<&str> = HashSet::new();
    for key in keys {
        let key = key
            .as_str()
            .filter(|key| !key.is_empty() && js::utf16_len(key) <= 300)?;
        if seen.insert(key) {
            out.push(key.to_owned());
        }
    }
    Some(out)
}

/// La clé de préférence d'une rubrique dans `music_list_prefs`.
pub fn shelf_list_key(section: &str) -> String {
    format!("library:{section}")
}

/// Les rangs rangés par l'ordre : les inconnus d'abord (entre eux, l'ordre
/// donné), puis les connus à leur rang.
pub fn order_by_shelf(keys: &[&str], order: &[String]) -> Vec<usize> {
    if order.is_empty() {
        return (0..keys.len()).collect();
    }
    let mut rank: HashMap<&str, i64> = HashMap::new();
    for (index, key) in order.iter().enumerate() {
        rank.entry(key.as_str()).or_insert(index as i64);
    }
    let mut decorated: Vec<(usize, i64)> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| (index, rank.get(key).copied().unwrap_or(-1)))
        .collect();
    decorated.sort_by_key(|(_, rank)| *rank);
    decorated.into_iter().map(|(index, _)| index).collect()
}

/// Un élément d'une rubrique, réduit à ce que la règle lit.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ShelfItem {
    /// Sa clé de rubrique (`shelfKeyOf`).
    pub key: String,
    /// Son drapeau : `true`, `false`, ou absent (inconnu : serveur d'avant).
    #[serde(default)]
    #[ts(optional)]
    pub favorite: Option<bool>,
}

/// Où prendre un élément rangé : dans la liste de la rubrique (le plus frais),
/// sinon dans les favoris servis par le serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "from", content = "index", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum ShelfRef {
    Listing(#[ts(type = "number")] usize),
    Favorites(#[ts(type = "number")] usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ShelfArrangement {
    pub favorites: Vec<ShelfRef>,
    /// Le reste : des rangs de la liste de la rubrique.
    pub rest: Vec<usize>,
}

/// La rubrique rangée : ses favoris en tête (une fois chacun), puis le reste, sans doublon.
pub fn arrange_shelf(
    favorites: &[ShelfItem],
    listing: &[ShelfItem],
    order: &[String],
    order_rest: bool,
) -> ShelfArrangement {
    let mut listed: HashMap<&str, usize> = HashMap::new();
    let mut listed_order: Vec<usize> = Vec::new();
    for (index, item) in listing.iter().enumerate() {
        if !listed.contains_key(item.key.as_str()) {
            listed.insert(&item.key, index);
            listed_order.push(index);
        }
    }
    let mut taken: HashSet<&str> = HashSet::new();
    let mut picked: Vec<(ShelfRef, &str)> = Vec::new();
    // L'objet de la liste est le plus frais (un geste le patche) ; un favori retiré n'en est plus un.
    let fresh_of = |key: &str, own: ShelfRef, own_flag: Option<bool>| match listed.get(key) {
        Some(index) => (ShelfRef::Listing(*index), listing[*index].favorite),
        None => (own, own_flag),
    };
    let candidates = favorites
        .iter()
        .enumerate()
        .map(|(index, item)| (item, ShelfRef::Favorites(index)))
        .chain(
            listing
                .iter()
                .enumerate()
                .filter(|(_, item)| item.favorite == Some(true))
                .map(|(index, item)| (item, ShelfRef::Listing(index))),
        );
    for (item, own) in candidates {
        if taken.contains(item.key.as_str()) {
            continue;
        }
        let (fresh, flag) = fresh_of(&item.key, own, item.favorite);
        if flag == Some(false) {
            continue;
        }
        taken.insert(&item.key);
        picked.push((fresh, &item.key));
    }
    let rest: Vec<usize> = listed_order
        .into_iter()
        .filter(|index| !taken.contains(listing[*index].key.as_str()))
        .collect();
    let favorite_keys: Vec<&str> = picked.iter().map(|(_, key)| *key).collect();
    let rest_keys: Vec<&str> = rest.iter().map(|index| listing[*index].key.as_str()).collect();
    ShelfArrangement {
        favorites: order_by_shelf(&favorite_keys, order)
            .into_iter()
            .map(|index| picked[index].0)
            .collect(),
        rest: if order_rest {
            order_by_shelf(&rest_keys, order)
                .into_iter()
                .map(|index| rest[index])
                .collect()
        } else {
            rest
        },
    }
}

/// Déplacer `key` à l'index `to` de sa section (un glisser). L'ordre inchangé
/// si la clé n'y est pas. Les clés des autres sections affichées (`keep`)
/// gardent leur rang relatif ; celles qui ne sont plus montrées sont oubliées.
pub fn shelf_order_after_move(
    order: &[String],
    section: &[String],
    key: &str,
    to: i64,
    keep: &[String],
) -> Vec<String> {
    if !section.iter().any(|known| known == key) {
        return order.to_vec();
    }
    let mut next: Vec<String> = section.iter().filter(|known| *known != key).cloned().collect();
    let at = to.max(0).min(next.len() as i64) as usize;
    next.insert(at, key.to_owned());
    let own: HashSet<&str> = next.iter().map(String::as_str).collect();
    let kept: HashSet<&str> = keep.iter().map(String::as_str).collect();
    let others: Vec<String> = order
        .iter()
        .filter(|known| kept.contains(known.as_str()) && !own.contains(known.as_str()))
        .cloned()
        .collect();
    next.iter().cloned().chain(others).take(MUSIC_SHELF_ORDER_MAX).collect()
}

/// « Mettre en haut » n'a de sens que pour ce qui n'y est pas déjà.
pub fn can_move_to_top(section: &[String], key: &str) -> bool {
    section
        .iter()
        .position(|known| known == key)
        .is_some_and(|index| index > 0)
}

/// Partagée : au moins un membre, ou le compte en est membre (`isSharedPlaylist`).
pub fn is_shared_playlist(sharing: Option<&Value>) -> bool {
    let Some(sharing) = sharing.filter(|sharing| js::truthy(Some(sharing))) else {
        return false;
    };
    js::text(sharing.get("role")) == Some("member")
        || sharing
            .get("members")
            .and_then(Value::as_array)
            .is_some_and(|members| !members.is_empty())
}

/// OÙ entre un titre ajouté à une playlist : EN TÊTE si le serveur le sait
/// (`music.addOnTop`) et qu'elle n'est pas partagée ; sinon `end`. Une playlist réglée « nouveaux titres en bas »
/// (`music.newTracksPlace`) : l'appelant passe `on_top` faux (`addPlace.ts`).
pub fn add_place(sharing: Option<&Value>, on_top: bool, end: Option<Value>) -> Option<Value> {
    if on_top && !is_shared_playlist(sharing) {
        Some(Value::from(0))
    } else {
        end
    }
}
