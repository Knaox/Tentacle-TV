//! Ce que le compte ATTEND d'une extension de demandes — les routes
//! facultatives `access` et `mine` du contrat `titles`
//! (`packages/shared/src/search/pluginTitlesMine.ts`), à l'identique.
//!
//! Seul l'ÉTAT voyage : les mots sont ceux de Tentacle (clés i18n de l'espace
//! `requests`). Un titre illisible, ou dans un état inconnu, est écarté —
//! jamais affiché à moitié.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::text::{bounded_text, field, is_integer, number, object_like, safe_image};
use super::titles::{TitleMediaType, parse_title_key};
use crate::watch_together::js_num::js_round;

/// Au plus autant de titres attendus : au-delà, la liste ne se lit plus.
pub const MAX_MY_TITLES: usize = 50;
const MAX_SEASONS: usize = 100;
/// Au-delà d'une semaine, un temps restant n'annonce plus rien d'utile.
const MAX_ETA_SECONDS: f64 = 7.0 * 24.0 * 3600.0;

/// Pas encore validé · en route · rangé dans la bibliothèque · bloqué en chemin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtMyTitleState")]
pub enum MyTitleState {
    Pending,
    Arriving,
    Importing,
    Blocked,
}

impl MyTitleState {
    /// Les mots de l'état, une seule source : sa clé i18n (espace `requests`).
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Pending => "requests:statePending",
            Self::Arriving => "requests:stateArriving",
            Self::Importing => "requests:stateImporting",
            Self::Blocked => "requests:stateBlocked",
        }
    }
}

/// « 42 % » : l'avancement d'un titre en route.
pub const MY_TITLE_PERCENT_KEY: &str = "requests:percent";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtMyTitle")]
pub struct MyTitle {
    pub key: String,
    pub media_type: TitleMediaType,
    pub tmdb_id: i64,
    pub title: String,
    pub year: Option<i64>,
    pub image_url: Option<String>,
    /// Les saisons demandées d'une série, croissantes ; `null` : un film, ou la série entière.
    pub seasons: Option<Vec<i64>>,
    pub state: MyTitleState,
    /// 0 à 100 quand le titre arrive et que l'avancement se sait.
    pub percent: Option<f64>,
    /// Les secondes qu'il lui reste, quand il arrive et que ça avance.
    pub eta_seconds: Option<f64>,
}

/// Le droit du compte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtTitlesAccess")]
pub struct TitlesAccess {
    /// Faux : compte bloqué, ou aucun type de titre permis.
    pub request: bool,
}

/// Le droit du compte ; illisible : rien — l'appelant le tient pour fermé.
pub fn read_titles_access(raw: Option<&Value>) -> Option<TitlesAccess> {
    let request = field(object_like(raw)?, "request")?.as_bool()?;
    Some(TitlesAccess { request })
}

fn read_year(value: Option<&Value>) -> Option<i64> {
    let year = match value? {
        Value::String(text) if text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit()) => {
            text.parse::<f64>().ok()?
        }
        other => other.as_f64()?,
    };
    (is_integer(year) && (1870.0..=2200.0).contains(&year)).then_some(year as i64)
}

fn read_seasons(value: Option<&Value>) -> Option<Vec<i64>> {
    let mut seasons: Vec<i64> = Vec::new();
    for entry in value?.as_array()? {
        if let Some(n) = entry.as_f64().filter(|n| is_integer(*n) && (0.0..1000.0).contains(n)) {
            let season = n as i64;
            if !seasons.contains(&season) {
                seasons.push(season);
            }
        }
        if seasons.len() >= MAX_SEASONS {
            break;
        }
    }
    seasons.sort_unstable();
    (!seasons.is_empty()).then_some(seasons)
}

fn read_percent(value: Option<&Value>) -> Option<f64> {
    number(value).map(|percent| percent.clamp(0.0, 100.0))
}

fn read_eta(value: Option<&Value>) -> Option<f64> {
    number(value)
        .filter(|eta| *eta > 0.0 && *eta <= MAX_ETA_SECONDS)
        .map(js_round)
}

/// Un titre attendu, validé champ par champ ; rien s'il ne se lit pas.
pub fn read_my_title(raw: Option<&Value>) -> Option<MyTitle> {
    let raw = object_like(raw)?;
    let key = field(raw, "key")?.as_str()?;
    let parsed = parse_title_key(key)?;
    let title = bounded_text(field(raw, "title"), 200)?;
    let state = serde_json::from_value::<MyTitleState>(field(raw, "state")?.clone()).ok()?;
    let arriving = state == MyTitleState::Arriving;
    Some(MyTitle {
        key: key.to_owned(),
        media_type: parsed.media_type,
        tmdb_id: parsed.tmdb_id,
        title,
        year: read_year(field(raw, "year")),
        image_url: safe_image(field(raw, "imageUrl")),
        seasons: (parsed.media_type == TitleMediaType::Tv)
            .then(|| read_seasons(field(raw, "seasons")))
            .flatten(),
        state,
        // L'avancement ne se dit que d'un titre en route.
        percent: arriving.then(|| read_percent(field(raw, "percent"))).flatten(),
        eta_seconds: arriving.then(|| read_eta(field(raw, "etaSeconds"))).flatten(),
    })
}

/// La réponse de `mine` : un titre par clé, dans l'ordre de l'extension, borné.
pub fn read_my_titles(raw: Option<&Value>) -> Vec<MyTitle> {
    let mut out: Vec<MyTitle> = Vec::new();
    let Some(items) = object_like(raw)
        .and_then(|raw| field(raw, "items"))
        .and_then(Value::as_array)
    else {
        return out;
    };
    for item in items {
        let Some(title) = read_my_title(Some(item)) else {
            continue;
        };
        if out.iter().any(|seen| seen.key == title.key) {
            continue;
        }
        out.push(title);
        if out.len() >= MAX_MY_TITLES {
            break;
        }
    }
    out
}

/// Un titre qu'on vient de demander, en tête des titres attendus (ou remis en
/// tête s'il y était) : la liste le montre aussitôt.
pub fn with_my_title(list: &[MyTitle], title: MyTitle) -> Vec<MyTitle> {
    let rest: Vec<MyTitle> = list.iter().filter(|other| other.key != title.key).cloned().collect();
    std::iter::once(title).chain(rest).take(MAX_MY_TITLES).collect()
}

/// Les saisons demandées, en morceaux lisibles — trois de suite ou plus font
/// un intervalle : [1, 2, 3, 4, 6] → « 1–4 », « 6 ».
pub fn season_runs(seasons: &[i64]) -> Vec<String> {
    let mut sorted = seasons.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out = Vec::new();
    let mut start = 0;
    while start < sorted.len() {
        let mut end = start;
        while end + 1 < sorted.len() && sorted[end + 1] == sorted[end] + 1 {
            end += 1;
        }
        if end - start >= 2 {
            out.push(format!("{}–{}", sorted[start], sorted[end]));
        } else {
            out.extend(sorted[start..=end].iter().map(i64::to_string));
        }
        start = end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_of_three_or_more_become_a_range() {
        assert_eq!(season_runs(&[1, 2, 3, 4, 6]), ["1–4", "6"]);
        assert_eq!(season_runs(&[2, 1]), ["1", "2"]);
        assert_eq!(season_runs(&[3, 3, 5, 4, 9, 0]), ["0", "3–5", "9"]);
        assert!(season_runs(&[]).is_empty());
    }

    #[test]
    fn states_name_their_words() {
        assert_eq!(MyTitleState::Arriving.i18n_key(), "requests:stateArriving");
        assert_eq!(MY_TITLE_PERCENT_KEY, "requests:percent");
    }
}
