//! LA PAGE DES STATISTIQUES D'UN TÉLÉPHONE, composée : chaque section, ses chiffres écrits, ses phrases, ses affiches. Une section
//! qui n'a rien à dire n'y est pas. L'app traduit et dessine ; la réponse brute du serveur ne la traverse plus.
//!
//! - `dates` : les jours et les mois en phrases ;
//! - `shares` : les parts du temps (genres, formats, décennies, écoute, pays, écrans) ;
//! - `titles` : films, séries, visages, ce qu'on aime ;
//! - `rhythm` : la frise et la semaine ;
//! - `figures` : les comptes, les traits, les records, d'où viennent les chiffres.

mod dates;
mod figures;
mod rhythm;
mod shares;
#[cfg(test)]
mod tests;
mod titles;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::format::{StatsLocale, format_number, format_percent, format_watch_time};
use super::insight_of;
use super::page::page_of;
use super::posters::{LOVED, posters_of};
use crate::context::CoreContext;
use crate::library::cards::image_url::{ImageBox, image_url_boxed};
use crate::text::said::Said;

pub use figures::{SheetFigure, SheetRecord, SheetTrait};
pub use rhythm::{SheetFrieze, SheetRhythm, SheetSlot, SheetStep};
pub use shares::{SheetBar, SheetShares};
pub use titles::{SheetPerson, SheetTaste, SheetTitle, SheetTitles};

/// Les traits de la carte de « Moi » : au-delà, ils ne se distingueraient plus.
const CARD_STEPS: usize = 46;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StatsSheet {
    /// Faux : ce compte n'a encore rien regardé.
    pub has_history: bool,
    /// La période n'a rien à raconter.
    pub empty: bool,
    /// « 328 », et « heures ».
    pub hero: String,
    pub hero_unit: Said,
    /// La carte de « Moi » : les derniers pas, de 0 à 1.
    pub steps: Vec<f64>,
    pub figures: Vec<SheetFigure>,
    /// Ce que ce temps représente, et d'où vient la mesure : une ligne.
    pub figures_note: Vec<Said>,
    /// Sous deux heures, le profil n'est pas encore net.
    pub little: bool,
    pub frieze: Option<SheetFrieze>,
    pub rhythm: SheetRhythm,
    pub traits: Vec<SheetTrait>,
    pub shares: Vec<SheetShares>,
    /// Films, puis séries.
    pub titles: Vec<SheetTitles>,
    pub actors: Vec<SheetPerson>,
    pub directors: Vec<SheetPerson>,
    pub records: Vec<SheetRecord>,
    pub taste: SheetTaste,
    /// Combien de titres attendent dans Ma liste ; `null` : aucun.
    pub waiting: Option<f64>,
    pub about: Vec<Said>,
}

/// L'adresse d'une affiche : l'identifiant du titre, l'étiquette de son image, la largeur, la qualité.
type Poster<'a> = dyn Fn(&str, Option<&str>, u32, u32) -> Option<String> + 'a;

/// Ce que chaque section lit : la réponse, et la façon d'écrire.
struct Writer<'a> {
    stats: &'a Value,
    locale: StatsLocale,
    offset_minutes: i32,
    /// L'affiche d'un titre de la bibliothèque.
    poster: &'a Poster<'a>,
}

impl Writer<'_> {
    fn duration(&self, seconds: f64) -> String {
        format_watch_time(seconds, self.locale)
    }

    fn percent(&self, share: f64) -> String {
        format_percent(share, self.locale)
    }

    fn number(&self, value: f64, decimals: usize) -> String {
        format_number(value, self.locale, decimals)
    }

    /// Une note : « 8 », « 7,5 ».
    fn rating(&self, value: f64) -> String {
        self.number(value, usize::from(value.fract() != 0.0))
    }
}

fn say(key: &str) -> Said {
    Said::key(format!("stats:{key}"))
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn card_steps(stats: &Value) -> Vec<f64> {
    let times = rows(&stats["timeline"]["buckets"]);
    let times: Vec<f64> = times
        .map(|step| number(&step["measuredSeconds"]) + number(&step["estimatedSeconds"]))
        .collect();
    let last = &times[times.len().saturating_sub(CARD_STEPS)..];
    let top = last.iter().copied().fold(1.0, f64::max);
    last.iter().map(|time| time / top).collect()
}

/// La page d'une réponse de `/api/stats/me`, dans la langue du compte et au jour de l'appareil.
pub fn sheet_of(context: &CoreContext, stats: &Value, lang: &str, offset_minutes: i32) -> StatsSheet {
    let jellyfin = context.jellyfin().ok();
    let image = |id: &str, tag: Option<&str>, size: ImageBox, quality: u32| {
        Some(image_url_boxed(
            jellyfin.as_ref()?,
            id,
            "Primary",
            size,
            Some(quality),
            tag,
        ))
    };
    let writer = Writer {
        stats,
        locale: StatsLocale::of(lang),
        offset_minutes,
        poster: &|id, tag, width, quality| image(id, tag, ImageBox::width(width), quality),
    };
    let loved = posters_of(&stats["taste"]["loved"], LOVED, |id, height, quality| {
        image(id, None, ImageBox::height(height), quality).unwrap_or_default()
    });
    compose(&writer, &loved)
}

fn compose(writer: &Writer<'_>, loved: &[Option<String>]) -> StatsSheet {
    let stats = writer.stats;
    let insight = insight_of(stats, writer.offset_minutes);
    let page = page_of(stats, &insight.badges, writer.locale);
    let hero_key = if page.hero.unit == "hours" {
        "unitHours"
    } else {
        "unitMinutes"
    };
    let waiting = number(&stats["taste"]["potential"]["count"]);
    let seconds = number(&stats["totals"]["seconds"]);
    StatsSheet {
        has_history: stats["hasHistory"].as_bool().unwrap_or(false),
        empty: page.empty,
        hero_unit: say(hero_key).with("count", page.hero.count),
        steps: card_steps(stats),
        figures: figures::cells(&page),
        figures_note: figures::note(writer),
        little: seconds > 0.0 && seconds < figures::LITTLE_S,
        frieze: insight.frieze.as_ref().map(|frieze| rhythm::frieze(writer, frieze)),
        rhythm: rhythm::week(writer, &insight.rhythm),
        traits: figures::traits(&page),
        shares: shares::all(writer, &page),
        titles: titles::rows_of(writer),
        actors: titles::people(&stats["people"]["actors"]),
        directors: titles::people(&stats["people"]["directors"]),
        records: figures::records(writer),
        taste: titles::taste(writer, loved),
        waiting: (waiting > 0.0).then_some(waiting),
        about: figures::about(writer),
        hero: page.hero.value,
    }
}
