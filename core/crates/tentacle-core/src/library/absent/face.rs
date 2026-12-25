//! CE QU'ON DESSINE d'un titre à la demande : son nom, son année, son affiche — les données publiques de TMDB —, et
//! la carte et le titre qu'on en fait pour la page d'une liste.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::extensions::titles::{TitleMediaType, parse_title_key};
use crate::jellyfin::models::MediaItem;
use crate::library::cards::markers::CardMarkers;
use crate::library::detail::watch_state::WatchStatus;
use crate::library::remote::card_model::CardModel;
use crate::library::remote::hero_text::format_duration;

const TMDB_IMG: &str = "https://image.tmdb.org/t/p/";
const POSTER: &str = "w500";
const BACKDROP: &str = "w780";
const TICKS_PER_MINUTE: f64 = 600_000_000.0;

/// Un titre que la bibliothèque n'a pas, tel qu'une carte le montre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, rename = "LibraryAbsentFace")]
pub struct AbsentFace {
    /// Sa clé TMDB (« movie:603 », « tv:1399 »).
    pub key: String,
    pub title: String,
    pub year: Option<i32>,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    /// Sa note publique, de 0 à 10.
    pub vote: Option<f64>,
    pub genres: Vec<String>,
    /// La durée d'un film.
    pub runtime_minutes: Option<f64>,
}

/// Le même, à sa place dans une liste.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AbsentTitle {
    pub face: AbsentFace,
    /// Quand il y est entré (millisecondes UTC), si on le sait.
    pub added_at: Option<i64>,
}

/// L'adresse d'une image TMDB à une autre taille ; une image d'ailleurs reste telle quelle. PUR.
fn sized(url: &str, size: &str) -> String {
    let path = url
        .strip_prefix(TMDB_IMG)
        .and_then(|rest| rest.split_once('/'))
        .map(|(_, path)| path);
    path.map_or_else(|| url.to_owned(), |path| format!("{TMDB_IMG}{size}/{path}"))
}

fn text<'a>(raw: &'a Value, name: &str) -> Option<&'a str> {
    raw.get(name).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn image(raw: &Value, name: &str, size: &str) -> Option<String> {
    text(raw, name)
        .filter(|path| path.starts_with('/'))
        .map(|path| format!("{TMDB_IMG}{size}{path}"))
}

impl AbsentFace {
    /// Un titre de la réponse du serveur (`PendingTitle`) ; `None` : sa clé ne se lit pas. Sans nom, il reste à compléter.
    pub fn read(raw: &Value) -> Option<Self> {
        let key = text(raw, "key").filter(|key| parse_title_key(key).is_some())?;
        let genres = raw.get("genres").and_then(Value::as_array);
        Some(Self {
            key: key.to_owned(),
            title: text(raw, "title").unwrap_or_default().to_owned(),
            year: raw
                .get("year")
                .and_then(Value::as_i64)
                .and_then(|year| i32::try_from(year).ok()),
            poster_url: image(raw, "posterPath", POSTER),
            backdrop_url: image(raw, "backdropPath", BACKDROP),
            vote: raw.get("voteAverage").and_then(Value::as_f64),
            genres: genres
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            runtime_minutes: raw.get("runtimeMinutes").and_then(Value::as_f64),
        })
    }

    /// On sait l'écrire : une carte sans nom ne se montre pas.
    pub fn is_named(&self) -> bool {
        !self.title.trim().is_empty()
    }

    pub fn is_series(&self) -> bool {
        parse_title_key(&self.key).is_some_and(|parsed| parsed.media_type == TitleMediaType::Tv)
    }

    /// Le titre tel que les filtres et les tris d'une liste le lisent. Son identifiant est sa clé TMDB : il ne désigne
    /// rien chez Jellyfin.
    pub fn item(&self) -> MediaItem {
        let tmdb = self.key.split_once(':').map(|(_, id)| id.to_owned());
        let minutes = self
            .runtime_minutes
            .filter(|minutes| *minutes > 0.0 && !self.is_series());
        MediaItem {
            id: self.key.clone(),
            name: self.title.clone(),
            r#type: if self.is_series() { "Series" } else { "Movie" }.to_owned(),
            production_year: self.year,
            community_rating: self.vote.filter(|vote| *vote > 0.0),
            genres: (!self.genres.is_empty()).then(|| self.genres.clone()),
            run_time_ticks: minutes.map(|minutes| (minutes * TICKS_PER_MINUTE) as i64),
            provider_ids: tmdb.map(|id| BTreeMap::from([("Tmdb".to_owned(), id)])),
            ..MediaItem::default()
        }
    }

    /// Sa carte : ce que Jellyfin aurait donné d'un titre présent, moins ce qu'il ne sait pas d'un absent.
    pub fn card(&self) -> CardModel {
        let item = self.item();
        CardModel {
            key: self.key.clone(),
            markers: CardMarkers {
                community_rating: item.community_rating,
                user_score: None,
                statuses: Vec::new(),
                device: None,
            },
            markers_empty: item.community_rating.is_none(),
            marker_label_parts: Vec::new(),
            list_target_id: self.key.clone(),
            banner: None,
            poster: None,
            logo: None,
            banner_url: self.backdrop_url.as_deref().map(|url| sized(url, BACKDROP)),
            poster_url: self.poster_url.as_deref().map(|url| sized(url, POSTER)),
            logo_url: None,
            banner_halo_url: None,
            watch_status: WatchStatus::Unwatched,
            progress_percent: 0.0,
            quality_badges: None,
            latest_caption: None,
            episode_code: None,
            detail_query: String::new(),
            runtime_label: format_duration(item.run_time_ticks),
            resume_frame: None,
            item,
        }
    }

    /// Ce qu'on savait déjà complète ce qui vient d'arriver, sans rien écraser.
    pub fn completed_by(mut self, known: &Self) -> Self {
        if !self.is_named() {
            self.title.clone_from(&known.title);
        }
        self.year = self.year.or(known.year);
        self.poster_url = self.poster_url.or_else(|| known.poster_url.clone());
        self.backdrop_url = self.backdrop_url.or_else(|| known.backdrop_url.clone());
        self.vote = self.vote.or(known.vote);
        self.runtime_minutes = self.runtime_minutes.or(known.runtime_minutes);
        if self.genres.is_empty() {
            self.genres.clone_from(&known.genres);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_server_tells_a_title_and_its_card_shows_it() {
        let face = AbsentFace::read(&json!({ "key": "movie:603", "title": "Matrix", "year": 1999,
            "posterPath": "/p.jpg", "backdropPath": "/b.jpg", "voteAverage": 8.2, "genres": ["Action"],
            "runtimeMinutes": 136, "addedAt": 5 }))
        .unwrap();
        let card = face.card();
        assert_eq!(
            card.poster_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w500/p.jpg")
        );
        assert_eq!(
            card.banner_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w780/b.jpg")
        );
        assert_eq!(
            (card.item.r#type.as_str(), card.item.production_year),
            ("Movie", Some(1999))
        );
        assert_eq!(card.runtime_label.as_deref(), Some("2h 16min"));
        assert_eq!(card.item.provider_id("Tmdb"), Some("603"));
        assert_eq!(card.list_target_id, "movie:603");
        assert!(AbsentFace::read(&json!({ "key": "603", "title": "Matrix" })).is_none());
    }

    #[test]
    fn an_image_from_elsewhere_keeps_its_address() {
        assert_eq!(
            sized("https://image.tmdb.org/t/p/w342/p.jpg", POSTER),
            "https://image.tmdb.org/t/p/w500/p.jpg"
        );
        assert_eq!(
            sized("https://exemple.test/p.jpg", POSTER),
            "https://exemple.test/p.jpg"
        );
    }

    #[test]
    fn a_nameless_title_takes_what_was_known() {
        let bare = AbsentFace {
            key: "tv:1399".into(),
            ..AbsentFace::default()
        };
        let known = AbsentFace {
            title: "Une série".into(),
            year: Some(2011),
            ..bare.clone()
        };
        assert!(!bare.is_named());
        let whole = bare.completed_by(&known);
        assert_eq!((whole.title.as_str(), whole.year), ("Une série", Some(2011)));
        assert!(whole.is_series());
        assert_eq!(whole.item().r#type, "Series");
    }
}
