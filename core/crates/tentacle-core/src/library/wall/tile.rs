//! UNE TUILE : ce qu'une affiche montre d'un titre, et rien de plus. Une carte (`CardModel`) porte son titre entier,
//! cinq kilo-octets et plus ; trois mille cartes ne traversent pas une porte. Une tuile en pèse trois cents octets.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::absent::merge::{is_absent, key_of};
use crate::library::cards::image_url::CardImageSizes;
use crate::library::cards::markers::CardStatusKind;
use crate::library::js_num::js_round;
use crate::library::remote::card_model::CardModel;

/// Sous cette part vue, pas de barre.
const STARTED: f64 = 1.0;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct TitleTile {
    /// Son nom dans la liste (l'identifiant du titre, `id~2` pour un doublon).
    pub key: String,
    pub id: String,
    /// `Movie`, `Series`, `Episode`, `BoxSet`…
    pub kind: String,
    /// Ce qui s'écrit : la série d'un épisode, sinon le titre.
    pub title: String,
    /// « S01E02 » d'un épisode, et son nom.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub episode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub year: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub genre: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub poster: Option<String>,
    /// Son image couchée ; seulement si l'on en a demandé la taille.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wide: Option<String>,
    /// La note de tous, sur dix, à une décimale.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rating: Option<f64>,
    /// La part vue, de 0 à 1 ; absente : pas commencé, ou vu.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub progress: Option<f64>,
    pub watched: bool,
    pub favorite: bool,
    pub listed: bool,
    /// Sa durée, en minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub minutes: Option<f64>,
    /// La même, écrite : « 2 h 08 ».
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub length: Option<String>,
    /// Le titre que Ma liste et le favori visent (la série d'un épisode).
    pub target: String,
    /// Ce que l'adresse de sa fiche porte en plus.
    #[serde(skip_serializing_if = "String::is_empty")]
    #[ts(optional, as = "Option<String>")]
    pub query: String,
    /// Sa clé TMDB (« tv:1399 »), quand Jellyfin la donne : les extensions le reconnaissent par elle.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title_key: Option<String>,
    /// Gardé, pas encore sur le serveur : son identifiant est une clé TMDB.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub on_demand: bool,
}

/// `2 h 16`, `12 min` : la durée telle que l'app l'écrit ; `None` sous la minute. PUR.
pub fn length(ticks: i64) -> Option<String> {
    let minutes = (ticks as f64 / 600_000_000.0).round() as i64;
    match minutes {
        ..1 => None,
        1..60 => Some(format!("{minutes} min")),
        _ => Some(format!("{} h {:02}", minutes / 60, minutes % 60)),
    }
}

/// La durée de tous ses films ; un titre qui n'en est pas un : on n'en dit rien. PUR.
pub fn whole_time(items: &[MediaItem]) -> Option<String> {
    let one = |item: &MediaItem| (item.r#type == "Movie").then(|| item.run_time_ticks.unwrap_or(0));
    items.iter().map(one).sum::<Option<i64>>().and_then(length)
}

pub fn minutes_of(ticks: Option<i64>) -> Option<f64> {
    let ticks = ticks.filter(|ticks| *ticks > 0)?;
    Some(js_round(ticks as f64 / 600_000_000.0).max(1.0))
}

impl From<&CardModel> for TitleTile {
    fn from(card: &CardModel) -> Self {
        let item = &card.item;
        let has = |kind| card.markers.statuses.contains(&kind);
        let watched = has(CardStatusKind::Watched);
        let episode = item.r#type == "Episode";
        let series = item.series_name.clone().filter(|_| episode);
        Self {
            key: card.key.clone(),
            id: item.id.clone(),
            kind: item.r#type.clone(),
            episode: series.is_some().then(|| match &card.episode_code {
                Some(code) => format!("{code} · {}", item.name),
                None => item.name.clone(),
            }),
            title: series.unwrap_or_else(|| item.name.clone()),
            year: item.production_year,
            genre: item.genres.as_ref().and_then(|genres| genres.first().cloned()),
            poster: card.poster_url.clone(),
            wide: card.banner_url.clone(),
            rating: card
                .markers
                .community_rating
                .map(|rating| js_round(rating * 10.0) / 10.0),
            progress: Some(card.progress_percent)
                .filter(|percent| *percent >= STARTED && !watched)
                .map(|percent| percent / 100.0),
            watched,
            favorite: has(CardStatusKind::Favorite),
            listed: has(CardStatusKind::Watchlist),
            minutes: minutes_of(item.run_time_ticks),
            length: item.run_time_ticks.and_then(length),
            target: card.list_target_id.clone(),
            query: card.detail_query.clone(),
            title_key: key_of(item),
            on_demand: is_absent(item),
        }
    }
}

/// Les tuiles de ces cartes. Une hauteur d'image couchée nulle : l'écran n'en montre pas.
pub fn tiles(cards: &[CardModel], sizes: CardImageSizes) -> Vec<TitleTile> {
    let wide = sizes.banner_height > 0;
    let tile = |card: &CardModel| TitleTile {
        wide: card.banner_url.clone().filter(|_| wide),
        ..card.into()
    };
    cards.iter().map(tile).collect()
}
