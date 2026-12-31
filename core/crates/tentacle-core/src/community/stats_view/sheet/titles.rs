//! Les titres et les visages qu'on a le plus regardés, et ce qu'on aime.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::{Writer, number, rows, say, text};
use crate::text::said::Said;

const PORTRAIT: &str = "https://image.tmdb.org/t/p/w185";
/// Une note à partir de laquelle un film compte parmi les préférés.
const LOVED_FROM: f64 = 6.0;
/// Une part d'animés plus petite ne dit rien.
const ANIME_FROM: f64 = 0.05;
const POSTER: (u32, u32) = (300, 80);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetTitle {
    /// Sa clé chez les recommandations, ou son identifiant.
    pub key: String,
    /// Son identifiant dans la bibliothèque ; `null` : elle ne l'a pas.
    pub id: Option<String>,
    pub name: String,
    pub poster: Option<String>,
    /// À dire à la suite, séparés d'une virgule.
    pub note: Vec<Said>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetTitles {
    pub key: String,
    pub title: Said,
    pub note: Said,
    pub titles: Vec<SheetTitle>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetPerson {
    pub key: String,
    pub name: String,
    pub note: Said,
    pub portrait: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetTaste {
    /// Vide : les recommandations n'ont pas encore de profil.
    pub loved: Vec<SheetTitle>,
    /// Les avis donnés ; chacun, ses morceaux à dire à la suite.
    pub signals: Vec<Vec<Said>>,
}

/// Comment lire l'ordre des films : par vos avis ; au temps passé quand vous n'avez rien dit d'aucun ; les plus récents
/// d'abord pour un serveur qui ne sait pas classer.
fn movies_mode(stats: &Value) -> &'static str {
    let loved = |title: &Value| {
        title["rating"].as_f64().is_some_and(|rating| rating >= LOVED_FROM)
            || matches!(title["verdict"].as_str(), Some("superlike" | "like"))
            || title["favorite"] == true
            || number(&title["viewings"]) >= 2.0
    };
    match stats["moviesOrder"].as_str() {
        None | Some("recent") => "recent",
        _ if rows(&stats["movies"]).any(loved) => "preference",
        _ => "time",
    }
}

impl Writer<'_> {
    fn rated(&self, rating: f64) -> Said {
        say("reason_rating").with("rating", self.rating(rating))
    }

    /// L'avis d'abord : c'est lui qui classe. Puis les épisodes, le temps ; deux choses au plus.
    fn title_note(&self, title: &Value, recent: bool) -> Vec<Said> {
        if let Some(date) = text(&title["lastPlayedAt"])
            .filter(|_| recent)
            .and_then(|at| self.iso_day(at, false))
        {
            return vec![say("movieSeenOn").with("date", date)];
        }
        let (episodes, seconds, viewings) = (
            number(&title["episodes"]),
            number(&title["seconds"]),
            number(&title["viewings"]),
        );
        let reason = if let Some(rating) = title["rating"].as_f64() {
            Some(self.rated(rating))
        } else if let Some(verdict) = text(&title["verdict"]) {
            Some(say(&format!("reason_{verdict}")))
        } else if title["favorite"] == true {
            Some(say("reason_favorite"))
        } else {
            (title["kind"] == "movie" && viewings >= 2.0).then(|| say("viewings").with("count", viewings))
        };
        let episodes = (episodes > 0.0).then(|| say("seriesEpisodes").with("count", episodes));
        let time = (seconds >= 60.0).then(|| Said::text(self.duration(seconds)));
        [reason, episodes, time].into_iter().flatten().take(2).collect()
    }

    fn row(&self, title: &Value, recent: bool) -> Option<SheetTitle> {
        let id = text(&title["id"])?;
        Some(SheetTitle {
            key: id.to_owned(),
            poster: (self.poster)(id, text(&title["primaryTag"]), POSTER.0, POSTER.1),
            id: Some(id.to_owned()),
            name: text(&title["name"]).unwrap_or_default().to_owned(),
            note: self.title_note(title, recent),
        })
    }

    fn reasons(&self, title: &Value) -> Vec<Said> {
        let reasons = rows(&title["reasons"]).filter_map(Value::as_str).take(2);
        reasons
            .map(|reason| match title["rating"].as_f64() {
                Some(rating) if reason == "rating" => self.rated(rating),
                _ => say(&format!("reason_{reason}")),
            })
            .collect()
    }
}

pub(super) fn rows_of(writer: &Writer<'_>) -> Vec<SheetTitles> {
    let mode = movies_mode(writer.stats);
    let section = |key: &str, title: &str, note: Said, recent: bool| {
        let list = if key == "movies" { "movies" } else { "topSeries" };
        let titles = rows(&writer.stats[list]).filter_map(|title| writer.row(title, recent));
        SheetTitles {
            key: key.to_owned(),
            title: say(title),
            note,
            titles: titles.collect(),
        }
    };
    let favorites = if mode == "preference" {
        "moviesFavoritesTitle"
    } else {
        "moviesTitle"
    };
    let sections = [
        section(
            "movies",
            favorites,
            say(&format!("moviesHint_{mode}")),
            mode == "recent",
        ),
        section("series", "seriesTitle", say("seriesHint"), false),
    ];
    sections
        .into_iter()
        .filter(|section| !section.titles.is_empty())
        .collect()
}

pub(super) fn people(list: &Value) -> Vec<SheetPerson> {
    rows(list)
        .map(|person| SheetPerson {
            key: format!(
                "{}-{}",
                text(&person["role"]).unwrap_or_default(),
                number(&person["tmdbId"])
            ),
            name: text(&person["name"]).unwrap_or_default().to_owned(),
            note: say("personTitles").with("count", number(&person["titles"])),
            portrait: text(&person["profilePath"]).map(|path| format!("{PORTRAIT}{path}")),
        })
        .collect()
}

pub(super) fn taste(writer: &Writer<'_>, posters: &[Option<String>]) -> SheetTaste {
    let taste = &writer.stats["taste"];
    if taste["available"] != true {
        return SheetTaste {
            loved: Vec::new(),
            signals: Vec::new(),
        };
    }
    let loved = rows(&taste["loved"]).enumerate().map(|(at, title)| SheetTitle {
        key: text(&title["key"]).unwrap_or_default().to_owned(),
        id: text(&title["jellyfinId"]).map(str::to_owned),
        name: text(&title["title"]).unwrap_or_default().to_owned(),
        poster: posters.get(at).cloned().flatten(),
        note: writer.reasons(title),
    });
    let given = ["ratings", "superlikes", "likes", "dislikes", "likedPeople", "favorites"];
    let given = given.map(|key| (key, number(&taste["signals"][key])));
    let mut signals: Vec<Vec<Said>> = given
        .iter()
        .filter(|(_, count)| *count > 0.0)
        .map(|(key, count)| {
            let named = say(&format!("signal_{key}")).with("count", *count);
            vec![Said::text(writer.number(*count, 0)), named]
        })
        .collect();
    if let Some(average) = taste["signals"]["ratingAverage"].as_f64() {
        signals.push(vec![say("signalAverage").with("average", writer.number(average, 1))]);
    }
    let anime = number(&taste["animeShare"]);
    if anime >= ANIME_FROM {
        signals.push(vec![say("tasteAnime").with("share", writer.percent(anime))]);
    }
    SheetTaste {
        loved: loved.collect(),
        signals,
    }
}
