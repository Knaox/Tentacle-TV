//! Ce qu'on regarde, en parts du temps.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::{Writer, number, rows, say, text};
use crate::community::stats_view::page::StatsPage;
use crate::text::said::Said;

/// Sous 1 %, « autres » ou « inconnue » ne valent pas une ligne.
const LEAST: f64 = 0.01;

/// « VF ou VO ? » : dans l'ordre où les montrer.
const VERSIONS: [&str; 3] = ["local", "original", "otherDubs"];

/// Une barre : sa longueur dit tout, le nombre le précise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetBar {
    pub key: String,
    pub label: Said,
    /// De 0 à 1.
    pub share: f64,
    /// « 34 % », puis « 75 h ».
    pub value: String,
    pub aside: Option<String>,
}

/// Une section de barres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetShares {
    pub key: String,
    pub title: Said,
    pub note: Option<Said>,
    /// De grands chiffres au-dessus des barres (VF, VO).
    pub versions: Vec<SheetBar>,
    pub bars: Vec<SheetBar>,
    /// Au pied, ou seule : ce qui manque encore pour le dire.
    pub foot: Option<Said>,
}

impl SheetShares {
    fn new(key: &str, note: Option<Said>, bars: Vec<SheetBar>) -> Self {
        Self {
            key: key.to_owned(),
            title: say(&format!("{key}Title")),
            note,
            versions: Vec::new(),
            bars,
            foot: None,
        }
    }
}

impl Writer<'_> {
    fn bar(&self, key: &str, label: Said, share: f64, seconds: f64) -> SheetBar {
        SheetBar {
            key: key.to_owned(),
            label,
            share,
            value: self.percent(share),
            aside: Some(self.duration(seconds)),
        }
    }

    /// Une ligne nommée par le serveur (un pays, une langue).
    fn named(&self, row: &Value) -> SheetBar {
        let label = Said::text(text(&row["label"]).unwrap_or_default());
        self.bar(
            text(&row["key"]).unwrap_or_default(),
            label,
            number(&row["share"]),
            number(&row["seconds"]),
        )
    }

    fn rest(&self, key: &str, label: &str, share: f64, base: f64) -> Option<SheetBar> {
        (share >= LEAST).then(|| self.bar(key, say(label), share, share * base))
    }

    fn genres(&self, page: &StatsPage) -> Option<SheetShares> {
        let bars = page.genres.iter().map(|genre| SheetBar {
            key: genre.key.clone(),
            label: Said::text(genre.label.clone()),
            share: genre.share,
            value: genre.percent.clone(),
            aside: Some(genre.time.clone()),
        });
        let section = SheetShares::new("genres", Some(say("genresNote")), bars.collect());
        (!section.bars.is_empty()).then_some(section)
    }

    fn split(&self) -> Option<SheetShares> {
        let split = &self.stats["split"];
        let parts = [
            ("movies", "movieSeconds"),
            ("series", "seriesSeconds"),
            ("anime", "animeSeconds"),
        ];
        let parts = parts.map(|(key, field)| (key, number(&split[field])));
        let total: f64 = parts.iter().map(|(_, seconds)| seconds).sum();
        let bars = parts.iter().filter(|(_, seconds)| *seconds > 0.0);
        let bars = bars.map(|(key, seconds)| self.bar(key, say(&format!("split_{key}")), seconds / total, *seconds));
        (total > 0.0).then(|| SheetShares::new("split", None, bars.collect()))
    }

    /// Chacune se mesure à la plus regardée, pas au tout.
    fn decades(&self) -> Option<SheetShares> {
        let decades: Vec<(f64, f64)> = rows(&self.stats["decades"])
            .map(|one| (number(&one["decade"]), number(&one["seconds"])))
            .collect();
        let top = decades.iter().map(|(_, seconds)| *seconds).fold(1.0, f64::max);
        let bars = decades.iter().map(|(decade, seconds)| SheetBar {
            key: format!("{decade}"),
            label: say("decadeLabel").with("decade", *decade),
            share: seconds / top,
            value: self.duration(*seconds),
            aside: None,
        });
        (!decades.is_empty()).then(|| SheetShares::new("decades", None, bars.collect()))
    }

    /// D'après la piste LUE. Trop peu de séances : la page dit depuis quand elle mesure, jamais un pourcentage tiré de trois films.
    fn listening(&self) -> Option<SheetShares> {
        let one = &self.stats["listening"];
        let since = text(&one["since"]);
        let date = since
            .and_then(|since| self.iso_day(since, true))
            .unwrap_or(Said::text(""));
        let mut bars: Vec<SheetBar> = rows(&one["languages"]).map(|row| self.named(row)).collect();
        if !one["versions"].is_object() && bars.is_empty() {
            since?;
            let mut pending = SheetShares::new("listening", None, bars);
            pending.foot = Some(say("listeningPending").with("date", date));
            return Some(pending);
        }
        let known = number(&one["knownSeconds"]);
        bars.extend(self.rest("other", "listeningOther", number(&one["otherShare"]), known));
        let heard = VERSIONS.map(|key| (key, number(&one["versions"][key])));
        // La version qui domine ; à égalité, la première.
        let lead = heard.iter().fold(None, |best: Option<&(&str, f64)>, next| match best {
            Some(best) if next.1 <= best.1 => Some(best),
            _ if next.1 > 0.0 => Some(next),
            best => best,
        });
        let note = match lead {
            Some((version, _)) => say(&format!("listeningHeadline_{version}")),
            None => say("listeningHint"),
        };
        let mut section = SheetShares::new("listening", Some(note), bars);
        let shown = heard.iter().filter(|(_, share)| *share > 0.0);
        section.versions = shown
            .map(|(key, share)| SheetBar {
                key: (*key).to_owned(),
                label: say(&format!("version_{key}")),
                share: *share,
                value: self.percent(*share),
                aside: None,
            })
            .collect();
        section.foot = Some(
            say("listeningBase")
                .with("date", date)
                .with("duration", self.duration(known)),
        );
        Some(section)
    }

    fn origins(&self) -> Option<SheetShares> {
        let origins = &self.stats["origins"];
        let total = number(&self.stats["totals"]["seconds"]);
        let mut bars: Vec<SheetBar> = rows(&origins["countries"]).map(|row| self.named(row)).collect();
        if bars.is_empty() {
            return None;
        }
        bars.extend(self.rest("other", "originsOther", number(&origins["otherShare"]), total));
        bars.extend(self.rest("unknown", "originsUnknown", number(&origins["unknownShare"]), total));
        Some(SheetShares::new("origins", Some(say("originsHint")), bars))
    }

    fn devices(&self) -> Option<SheetShares> {
        let total: f64 = rows(&self.stats["devices"]).map(|one| number(&one["seconds"])).sum();
        let bars = rows(&self.stats["devices"]).map(|one| {
            let (device, client) = (text(&one["device"]).unwrap_or("other"), text(&one["client"]));
            let label = match client {
                Some(client) if device == "other" => Said::text(client),
                _ => say(&format!("device_{device}")),
            };
            let seconds = number(&one["seconds"]);
            self.bar(
                &format!("{device}|{}", client.unwrap_or_default()),
                label,
                seconds / total,
                seconds,
            )
        });
        (total > 0.0).then(|| SheetShares::new("devices", Some(say("devicesHint")), bars.collect()))
    }
}

pub(super) fn all(writer: &Writer<'_>, page: &StatsPage) -> Vec<SheetShares> {
    let sections = [
        writer.genres(page),
        writer.split(),
        writer.decades(),
        writer.listening(),
        writer.origins(),
        writer.devices(),
    ];
    sections.into_iter().flatten().collect()
}
