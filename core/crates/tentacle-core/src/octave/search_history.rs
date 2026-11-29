//! L'HISTORIQUE de la recherche du COMPTE — `music/musicSearchHistory.ts`
//! (fichier du CONTRAT, capacité `music.searchHistory`). Sa copie sur
//! l'appareil : `search_history_device.rs`.
//!
//! Les recherches récentes (le texte validé, comparé sans casse ni espaces
//! doublés, la forme tapée gardée) et les titres récemment recherchés (un
//! INSTANTANÉ du titre, que le cœur ne fait que garder). Le plus récent en
//! tête, une entrée une fois.
//!
//! ⚠️ Deux écarts connus avec JavaScript, sans effet hors de leurs marges :
//! `toLocaleLowerCase` suivait la langue de l'appareil (turc, lituanien) — ici
//! la règle commune d'Unicode ; la taille d'un instantané se comptait sur le
//! JSON de JavaScript — ici de même, sauf l'écriture d'un nombre à virgule.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use ts_rs::TS;

use super::js;
use super::track::Track;
use crate::text::{is_js_whitespace, js_trim};

/// Ce que le serveur garde de chaque sorte (les clients en montrent moins).
pub const MUSIC_SEARCH_HISTORY_MAX: usize = 20;
pub const MUSIC_SEARCH_QUERY_MIN: usize = 2;
pub const MUSIC_SEARCH_QUERY_MAX: usize = 200;
/// L'instantané d'un titre, en JSON : au-delà, refusé.
pub const MUSIC_SEARCH_TRACK_SNAPSHOT_MAX: usize = 8_192;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicSearchQueryEntry {
    pub text: String,
    /// Millisecondes UTC.
    #[ts(type = "number")]
    pub at: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicSearchTrackEntry {
    #[ts(type = "Record<string, unknown>")]
    pub track: Track,
    #[ts(type = "number")]
    pub at: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct MusicSearchHistory {
    #[serde(default)]
    pub queries: Vec<MusicSearchQueryEntry>,
    #[serde(default)]
    pub tracks: Vec<MusicSearchTrackEntry>,
}

/// `text.trim().replace(/\s+/g, " ")`.
pub(super) fn squeezed(text: &str) -> String {
    let mut out = String::new();
    let mut in_space = false;
    for c in js_trim(text).chars() {
        if is_js_whitespace(c) {
            in_space = true;
            continue;
        }
        if in_space {
            out.push(' ');
            in_space = false;
        }
        out.push(c);
    }
    out
}

/// La forme gardée d'une requête (espaces resserrés), `None` si trop courte,
/// trop longue ou pas du texte.
pub fn normalize_search_query(value: Option<&Value>) -> Option<String> {
    let text = squeezed(value?.as_str()?);
    (MUSIC_SEARCH_QUERY_MIN..=MUSIC_SEARCH_QUERY_MAX)
        .contains(&js::utf16_len(&text))
        .then_some(text)
}

/// Deux requêtes sont la même sans casse (« Daft Punk » = « daft punk »).
pub fn search_query_key(text: &str) -> String {
    squeezed(text).to_lowercase()
}

/// La longueur de `JSON.stringify(value)`, en unités UTF-16.
fn json_len(value: &Value) -> usize {
    match value {
        Value::Number(number) => number_len(number),
        Value::Array(items) => 2 + items.len().saturating_sub(1) + items.iter().map(json_len).sum::<usize>(),
        Value::Object(fields) => {
            2 + fields.len().saturating_sub(1)
                + fields
                    .iter()
                    .map(|(key, inner)| js::utf16_len(&Value::from(key.as_str()).to_string()) + 1 + json_len(inner))
                    .sum::<usize>()
        }
        other => js::utf16_len(&other.to_string()),
    }
}

/// Un nombre tel que JavaScript l'écrit : `1` pour `1.0`, `1e+21` pour `1e21`.
fn number_len(number: &Number) -> usize {
    if number.is_i64() || number.is_u64() {
        return number.to_string().len();
    }
    let float = number.as_f64().unwrap_or(0.0);
    if float.fract() == 0.0 && float.abs() < 1.0e21 {
        return format!("{float:.0}").len();
    }
    let written = number.to_string();
    let positive_exponent = written
        .split_once('e')
        .is_some_and(|(_, exponent)| !exponent.starts_with('-'));
    written.len() + usize::from(positive_exponent)
}

/// Un instantané de titre acceptable : sa forme (clé, titre, artistes) et sa
/// taille, rien de plus.
pub fn search_track_snapshot(value: Option<&Value>) -> Option<&Map<String, Value>> {
    let fields = value?.as_object()?;
    let key = js::text(fields.get("key"))?;
    let shaped = !key.is_empty()
        && js::utf16_len(key) <= 300
        && js::text(fields.get("title")).is_some()
        && fields.get("artists").is_some_and(Value::is_array);
    (shaped && json_len(value?) <= MUSIC_SEARCH_TRACK_SNAPSHOT_MAX).then_some(fields)
}

/// Une date reçue : un nombre fini, jamais dans le futur, sinon `now`.
fn date_of(value: Option<&Value>, now: f64) -> Value {
    match value.and_then(Value::as_f64) {
        Some(at) if value.is_some_and(Value::is_number) && at.is_finite() && at > 0.0 => js::number(at.min(now)),
        _ => js::number(now),
    }
}

/// Le corps d'un ajout : entrées valides seulement (au plus vingt de chaque) ;
/// `None` s'il est mal formé.
pub fn parse_search_history_add(body: &Value, now: f64) -> Option<MusicSearchHistory> {
    let fields = body.as_object()?;
    let list = |name: &str| match fields.get(name) {
        None => Some(&[][..]),
        Some(Value::Array(items)) if items.len() <= MUSIC_SEARCH_HISTORY_MAX => Some(items.as_slice()),
        Some(_) => None,
    };
    let (queries, tracks) = (list("queries")?, list("tracks")?);
    Some(MusicSearchHistory {
        queries: queries
            .iter()
            .filter_map(|entry| {
                let text = normalize_search_query(entry.get("text"))?;
                Some(MusicSearchQueryEntry {
                    text,
                    at: date_of(entry.get("at"), now),
                })
            })
            .collect(),
        tracks: tracks
            .iter()
            .filter_map(|entry| {
                let track = search_track_snapshot(entry.get("track"))?;
                Some(MusicSearchTrackEntry {
                    track: Track(track.clone()),
                    at: date_of(entry.get("at"), now),
                })
            })
            .collect(),
    })
}

/// Ce qu'on efface : une recherche, un titre, ou tout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum MusicSearchHistoryForget {
    Query { text: String },
    Track { key: String },
    All,
}

/// Le corps d'un « effacer », `None` s'il est mal formé.
pub fn parse_search_history_forget(body: &Value) -> Option<MusicSearchHistoryForget> {
    match js::text(body.get("kind"))? {
        "all" => Some(MusicSearchHistoryForget::All),
        "query" => js::text(body.get("text"))
            .filter(|text| !js_trim(text).is_empty())
            .map(|text| MusicSearchHistoryForget::Query { text: text.to_owned() }),
        "track" => js::text(body.get("key"))
            .filter(|key| !key.is_empty())
            .map(|key| MusicSearchHistoryForget::Track { key: key.to_owned() }),
        _ => None,
    }
}

fn at_of(at: &Value) -> f64 {
    at.as_f64().unwrap_or(f64::NAN)
}

fn newest_first<T: Clone>(list: Vec<T>, at: impl Fn(&T) -> f64, key_of: impl Fn(&T) -> String, max: usize) -> Vec<T> {
    let mut sorted = list;
    sorted.sort_by(|a, b| at(b).partial_cmp(&at(a)).unwrap_or(std::cmp::Ordering::Equal));
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for entry in sorted {
        if !seen.insert(key_of(&entry)) {
            continue;
        }
        out.push(entry);
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Ajoute des entrées : la plus récente de chaque clé gagne, le plus récent
/// en tête, `max` de chaque sorte.
pub fn merge_search_history(current: &MusicSearchHistory, add: &MusicSearchHistory, max: usize) -> MusicSearchHistory {
    let queries: Vec<MusicSearchQueryEntry> = add.queries.iter().chain(&current.queries).cloned().collect();
    let tracks: Vec<MusicSearchTrackEntry> = add.tracks.iter().chain(&current.tracks).cloned().collect();
    MusicSearchHistory {
        queries: newest_first(
            queries,
            |entry| at_of(&entry.at),
            |entry| search_query_key(&entry.text),
            max,
        ),
        tracks: newest_first(
            tracks,
            |entry| at_of(&entry.at),
            |entry| entry.track.key().to_owned(),
            max,
        ),
    }
}

/// Retire une entrée (ou tout).
pub fn forget_in_search_history(current: &MusicSearchHistory, forget: &MusicSearchHistoryForget) -> MusicSearchHistory {
    match forget {
        MusicSearchHistoryForget::All => MusicSearchHistory::default(),
        MusicSearchHistoryForget::Query { text } => {
            let key = search_query_key(text);
            MusicSearchHistory {
                queries: current
                    .queries
                    .iter()
                    .filter(|entry| search_query_key(&entry.text) != key)
                    .cloned()
                    .collect(),
                tracks: current.tracks.clone(),
            }
        }
        MusicSearchHistoryForget::Track { key } => MusicSearchHistory {
            queries: current.queries.clone(),
            tracks: current
                .tracks
                .iter()
                .filter(|entry| entry.track.key() != key)
                .cloned()
                .collect(),
        },
    }
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
