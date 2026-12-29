//! LA FRISE, règle PURE : ce que le serveur dit du temps passé, pas par pas, et de quels titres il connaît
//! la date. Rien n'est inventé.
//!
//! - La HAUTEUR d'une colonne est le temps du pas, exact. Le serveur donne des jours sur 30 jours, des
//!   mois sur l'année, des mois ou des années depuis le début : la frise prend le pas qu'il donne.
//! - Ses COULEURS : les titres vus pour la DERNIÈRE fois dans ce pas (films et séries de la réponse, un
//!   jour chacun). Leur bande a la largeur de leur temps ; le reste du pas est INCONNU, et se dit tel.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::iso_date::js_date_parse;
use crate::text::calendar::civil_from_days;
#[cfg(test)]
use crate::text::calendar::days_from_civil;

const DAY_MS: i64 = 86_400_000;

/// Un titre daté : son nom, son temps sur la période, le jour local de sa dernière lecture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsFriezeTitle")]
pub struct Dated {
    pub id: String,
    pub name: String,
    pub seconds: f64,
    /// « AAAA-MM-JJ ».
    pub day: String,
}

/// La bande d'un titre dans sa colonne, de `from` à `to` (parts de sa largeur).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsFriezeBand")]
pub struct Band {
    /// Son rang dans `Frieze::titles`.
    pub title: usize,
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsFriezeColumn")]
pub struct Column {
    /// « AAAA-MM-JJ », « AAAA-MM » ou « AAAA ».
    pub key: String,
    pub measured: f64,
    pub estimated: f64,
    /// Dans l'ordre des jours.
    pub bands: Vec<Band>,
    /// Le titre qui y pèse le plus (son rang) : la couleur d'une colonne trop fine pour ses bandes.
    pub main: Option<usize>,
    /// Elle porte un repère au pied.
    pub labelled: bool,
}

impl Column {
    pub fn seconds(&self) -> f64 {
        self.measured + self.estimated
    }

    pub fn main_title(&self) -> Option<usize> {
        self.main
    }
}

fn widest(bands: &[Band]) -> Option<usize> {
    let wider = |a: &&Band, b: &&Band| (a.to - a.from).total_cmp(&(b.to - b.from));
    bands.iter().max_by(wider).map(|band| band.title)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsFriezeUnit")]
pub enum Unit {
    Day,
    Month,
    Year,
}

impl Unit {
    /// Ce qui, d'un jour, nomme son pas.
    fn part(self) -> usize {
        match self {
            Self::Day => 10,
            Self::Month => 7,
            Self::Year => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "StatsFrieze")]
pub struct Frieze {
    pub unit: Unit,
    pub columns: Vec<Column>,
    pub titles: Vec<Dated>,
    /// Le temps des titres « vus » sans date fiable : nulle part sur la frise.
    pub undated: f64,
    /// La colonne la plus haute.
    pub peak: Option<usize>,
}

/// Le jour local d'un instant ISO.
pub(super) fn local_day(iso: &str, offset_minutes: i32) -> Option<String> {
    let at = js_date_parse(iso)? + i64::from(offset_minutes) * 60_000;
    let (year, month, day) = civil_from_days(at.div_euclid(DAY_MS));
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// Les titres datés de la réponse, du plus ancien au plus récent.
fn dated(raw: &Value, offset_minutes: i32) -> Vec<Dated> {
    let lists = ["movies", "topSeries"]
        .into_iter()
        .filter_map(|key| raw[key].as_array());
    let mut titles: Vec<Dated> = lists
        .flatten()
        .filter_map(|title| {
            let seconds = title["seconds"].as_f64().filter(|seconds| *seconds >= 60.0)?;
            Some(Dated {
                id: title["id"].as_str()?.to_owned(),
                name: title["name"].as_str()?.to_owned(),
                seconds,
                day: local_day(title["lastPlayedAt"].as_str()?, offset_minutes)?,
            })
        })
        .collect();
    titles.sort_by(|a, b| a.day.cmp(&b.day));
    titles
}

/// Les bandes d'un pas de `total` secondes : un titre n'y dépasse jamais le temps du pas ; à plusieurs,
/// ils se serrent s'il le faut.
fn bands(titles: &[Dated], unit: Unit, key: &str, total: f64) -> Vec<Band> {
    if total <= 0.0 {
        return Vec::new();
    }
    let here: Vec<(usize, f64)> = titles
        .iter()
        .enumerate()
        .filter(|(_, title)| title.day.get(..unit.part()) == Some(key))
        .map(|(rank, title)| (rank, title.seconds.min(total)))
        .collect();
    let base = here.iter().map(|(_, seconds)| seconds).sum::<f64>().max(total);
    let mut at = 0.0;
    here.into_iter()
        .map(|(title, seconds)| {
            let from = at;
            at += seconds / base;
            Band {
                title,
                from: from as f32,
                to: at as f32,
            }
        })
        .collect()
}

impl Frieze {
    /// La frise d'une réponse ; `None` : elle n'en a pas.
    pub fn of(raw: &Value, offset_minutes: i32) -> Option<Self> {
        let timeline = &raw["timeline"];
        let unit = match timeline["unit"].as_str() {
            Some("month") => Unit::Month,
            Some("year") => Unit::Year,
            _ => Unit::Day,
        };
        let titles = dated(raw, offset_minutes);
        let columns: Vec<Column> = timeline["buckets"]
            .as_array()?
            .iter()
            .map(|bucket| {
                let key = bucket["key"].as_str().unwrap_or_default().to_owned();
                let measured = bucket["measuredSeconds"].as_f64().unwrap_or(0.0);
                let estimated = bucket["estimatedSeconds"].as_f64().unwrap_or(0.0);
                let bands = bands(&titles, unit, &key, measured + estimated);
                Column {
                    main: widest(&bands),
                    bands,
                    labelled: false,
                    key,
                    measured,
                    estimated,
                }
            })
            .collect();
        let mut frieze = (!columns.is_empty()).then(|| Self {
            unit,
            columns,
            titles,
            undated: timeline["undatedSeconds"].as_f64().unwrap_or(0.0),
            peak: None,
        })?;
        frieze.peak = frieze.peak();
        for rank in 0..frieze.columns.len() {
            frieze.columns[rank].labelled = frieze.labelled(rank);
        }
        Some(frieze)
    }

    /// La colonne la plus haute.
    pub fn peak(&self) -> Option<usize> {
        let (rank, column) = self
            .columns
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.seconds().total_cmp(&b.1.seconds()))?;
        (column.seconds() > 0.0).then_some(rank)
    }

    /// La colonne porte-t-elle un repère au pied ? Un mois ou une année : toutes, tant qu'elles ont la
    /// place ; des jours : le premier de chaque mois s'il y en a plus de deux, sinon un sur cinq.
    pub fn labelled(&self, rank: usize) -> bool {
        let count = self.columns.len();
        match self.unit {
            Unit::Year => return count <= 13 || (count - 1 - rank).is_multiple_of(count.div_ceil(12)),
            // Sur plus d'un an : un mois sur trois, dont janvier, qui porte son année.
            Unit::Month if count > 13 => {
                return ["-01", "-04", "-07", "-10"]
                    .iter()
                    .any(|end| self.columns[rank].key.ends_with(end));
            }
            Unit::Month => return true,
            Unit::Day => {}
        }
        if count > 62 {
            return self.columns[rank].key.ends_with("-01");
        }
        (count - 1 - rank).is_multiple_of(5)
    }
}

/// Les jours d'une année entière, « AAAA-MM-JJ ».
#[cfg(test)]
pub fn days_of(year: i64) -> Vec<String> {
    (days_from_civil(year, 1, 1)..days_from_civil(year + 1, 1, 1))
        .map(|day| {
            let (year, month, day) = civil_from_days(day);
            format!("{year:04}-{month:02}-{day:02}")
        })
        .collect()
}
