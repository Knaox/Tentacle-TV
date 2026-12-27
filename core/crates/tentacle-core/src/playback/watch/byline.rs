//! LA LIGNE SOUS LE TITRE du lecteur d'un téléphone : « 1960, Alfred Hitchcock » pour un film, « Saison 1, épisode 3,
//! Llamigos » pour un épisode. Les morceaux seulement : l'app les dit dans sa langue. Le bureau garde « S01E03 — Llamigos ».

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::offline::engine::local_playback::OfflineLocalSource;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "PlaybackWatchByline")]
pub struct WatchByline {
    /// Un film : son année, qui l'a réalisé (le premier).
    pub year: Option<f64>,
    pub director: Option<String>,
    /// Un épisode : sa saison (0 : les épisodes spéciaux), son rang, son nom.
    pub season: Option<f64>,
    pub episode: Option<f64>,
    pub episode_name: Option<String>,
}

impl WatchByline {
    /// Celle d'un titre gardé, d'après son seul fichier : on ne sait rien de l'année ni de qui a fait un film.
    pub fn of_kept(source: &OfflineLocalSource, is_episode: bool) -> Self {
        Self {
            season: source.parent_index_number.map(|n| n as f64),
            episode: source.index_number.map(|n| n as f64),
            episode_name: source.title.clone().filter(|_| is_episode),
            ..Self::default()
        }
    }
}

pub fn byline_of(item: &Value) -> WatchByline {
    let text = |key: &str| item.get(key).and_then(Value::as_str).filter(|text| !text.is_empty());
    let number = |key: &str| item.get(key).and_then(Value::as_f64);
    if text("Type") == Some("Episode") {
        return WatchByline {
            season: number("ParentIndexNumber"),
            episode: number("IndexNumber"),
            episode_name: text("Name").map(str::to_owned),
            ..WatchByline::default()
        };
    }
    let directs = |person: &&Value| person.get("Type").and_then(Value::as_str) == Some("Director");
    let mut people = item.get("People").and_then(Value::as_array).into_iter().flatten();
    WatchByline {
        year: number("ProductionYear"),
        director: people
            .find(directs)
            .and_then(|person| person.get("Name")?.as_str())
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        ..WatchByline::default()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_film_says_its_year_and_who_made_it() {
        let item = json!({
            "Type": "Movie", "Name": "Psychose", "ProductionYear": 1960,
            "People": [{ "Type": "Actor", "Name": "Janet Leigh" }, { "Type": "Director", "Name": "Alfred Hitchcock" }],
        });
        let said = byline_of(&item);
        assert_eq!(
            (said.year, said.director.as_deref()),
            (Some(1960.0), Some("Alfred Hitchcock"))
        );
        assert_eq!(said.episode_name, None);
    }

    #[test]
    fn an_episode_says_its_place_and_its_name_never_its_year() {
        let item = json!({
            "Type": "Episode", "Name": "Llamigos", "ParentIndexNumber": 1, "IndexNumber": 3, "ProductionYear": 2016,
        });
        let said = byline_of(&item);
        assert_eq!((said.season, said.episode, said.year), (Some(1.0), Some(3.0), None));
        assert_eq!(said.episode_name.as_deref(), Some("Llamigos"));
    }

    #[test]
    fn a_bare_title_says_nothing() {
        assert_eq!(
            byline_of(&json!({ "Type": "Video", "Name": "Vacances" })),
            WatchByline::default()
        );
    }
}
