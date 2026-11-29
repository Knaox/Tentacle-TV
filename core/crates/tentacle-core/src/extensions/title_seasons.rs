//! Les SAISONS d'une série, pour un client qui les choisit lui-même, et
//! celles qui MANQUENT aux séries que la bibliothèque a en partie — routes
//! facultatives `seasons` et `gaps` du contrat `titles`
//! (`pluginTitleSeasons.ts`, `pluginTitleGaps.ts`), à l'identique.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::text::{ExtBadge, bounded_text, field, is_integer, number, object_like, read_badge};

/// Au plus autant de saisons : au-delà, la feuille ne se lit plus.
pub const MAX_TITLE_SEASONS: usize = 100;
/// Au plus autant de séries par question (longueur d'URL), comme `state`.
pub const TITLE_GAPS_BATCH: usize = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtTitleSeason")]
pub struct TitleSeason {
    pub number: i64,
    /// Le nom de la saison ; `null` : le client le dit.
    pub name: Option<String>,
    /// Un entier positif, tel que l'extension le donne (un nombre de JavaScript).
    pub episode_count: Option<f64>,
    /// Où elle en est (« Disponible », « Demandée ») ; `null` : libre.
    pub badge: Option<ExtBadge>,
    /// Elle se demande d'un geste.
    pub requestable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitleSeasonsAnswer")]
pub struct TitleSeasonsAnswer {
    pub seasons: Vec<TitleSeason>,
    /// L'extension ne peut pas le dire : sa phrase (vide si elle n'en a pas), sinon `null`.
    pub failure: Option<String>,
}

/// Une saison, validée champ par champ ; illisible : rien.
pub fn read_season(raw: Option<&Value>) -> Option<TitleSeason> {
    let raw = object_like(raw)?;
    let season = number(field(raw, "number")).filter(|n| is_integer(*n) && (0.0..1000.0).contains(n))?;
    let count = number(field(raw, "episodeCount")).filter(|count| is_integer(*count) && *count >= 0.0);
    Some(TitleSeason {
        number: season as i64,
        name: bounded_text(field(raw, "name"), 80),
        episode_count: count,
        badge: read_badge(raw),
        requestable: field(raw, "requestable").and_then(Value::as_bool) == Some(true),
    })
}

/// Une liste de saisons : une saison illisible ou en double est écartée.
fn read_season_list(list: &[Value]) -> Vec<TitleSeason> {
    let mut seasons: Vec<TitleSeason> = Vec::new();
    for entry in list {
        let Some(season) = read_season(Some(entry)) else {
            continue;
        };
        if seasons.iter().any(|seen| seen.number == season.number) {
            continue;
        }
        seasons.push(season);
        if seasons.len() >= MAX_TITLE_SEASONS {
            break;
        }
    }
    seasons
}

/// La réponse de `seasons`, validée saison par saison.
pub fn read_title_seasons(raw: Option<&Value>) -> TitleSeasonsAnswer {
    let raw = object_like(raw);
    let list = raw.and_then(|raw| field(raw, "seasons")).and_then(Value::as_array);
    let refused = raw.and_then(|raw| field(raw, "ok")).and_then(Value::as_bool) == Some(false);
    TitleSeasonsAnswer {
        seasons: list.map(|list| read_season_list(list)).unwrap_or_default(),
        failure: refused.then(|| {
            raw.and_then(|raw| bounded_text(field(raw, "message"), 200))
                .unwrap_or_default()
        }),
    }
}

/// La réponse de `gaps`, validée série par série : seules les clés demandées
/// comptent, une série sans saison lisible n'a pas de trou.
pub fn read_title_gaps(raw: Option<&Value>, keys: &[String]) -> BTreeMap<String, Vec<TitleSeason>> {
    let mut out = BTreeMap::new();
    let Some(items) = object_like(raw)
        .and_then(|raw| field(raw, "items"))
        .filter(|items| items.is_object())
    else {
        return out;
    };
    for key in keys {
        let list = object_like(field(items, key))
            .and_then(|entry| field(entry, "seasons"))
            .and_then(Value::as_array);
        let seasons = list.map(|list| read_season_list(list)).unwrap_or_default();
        if !seasons.is_empty() {
            out.insert(key.clone(), seasons);
        }
    }
    out
}

/// Les saisons manquantes qui se demandent encore, dans leur ordre.
pub fn requestable_gaps(seasons: &[TitleSeason]) -> Vec<TitleSeason> {
    seasons.iter().filter(|season| season.requestable).cloned().collect()
}
