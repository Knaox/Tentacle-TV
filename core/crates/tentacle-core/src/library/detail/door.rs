//! Ce que la porte rend de la fiche d'un titre (`library.*`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::images::{
    PosterImageMode, ResolvedCardImage, ResolvedLogoImage, resolve_banner_image, resolve_logo_image,
    resolve_poster_image,
};
use super::ratings::{
    CardRating, CardRatingScope, RatingIdentity, card_rating_for, episode_rating_identity_for,
    missing_series_rating_ids, rating_identity_for_item, rating_key, tmdb_id_for_item,
};
use super::seasons::{SeasonSelection, SeasonSelectionInput, adjacent_season_ids, resolve_season_selection};
use super::watch_state::{
    NextEpisodeResult, SeriesPlayTarget, WatchStatus, format_episode_code_dot, format_episode_code_padded,
    format_position, get_next_episode, get_next_episode_label, get_progress_percent, get_watch_status,
    series_play_target,
};
use crate::jellyfin::models::MediaItem;

type Items = Vec<MediaItem>;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum DetailIntent {
    /// Vu, entamé, et l'avancement de titres.
    #[serde(rename = "watchStatus")]
    WatchStatus { items: Items },
    /// « 1:02:03 » — une position de lecture.
    #[serde(rename = "formatPosition")]
    FormatPosition {
        #[ts(type = "number")]
        ticks: i64,
    },
    /// « S01E02 » et « S1 · E2 » — le code d'un épisode.
    #[serde(rename = "episodeCode")]
    EpisodeCode {
        #[ts(optional = nullable)]
        season: Option<i32>,
        #[ts(optional = nullable)]
        episode: Option<i32>,
    },
    /// L'épisode à lancer d'une série, d'après ses épisodes dans l'ordre.
    #[serde(rename = "seriesWatchState")]
    SeriesWatchState { episodes: Items },
    /// Ce que « Lire » fait d'une série dont l'état est (ou n'est pas) connu.
    #[serde(rename = "seriesPlayTarget")]
    SeriesPlayTarget {
        #[ts(optional = nullable)]
        result: Option<NextEpisodeResult>,
    },
    /// La saison que la fiche d'une série ouvre.
    #[serde(rename = "seasonSelection", rename_all = "camelCase")]
    SeasonSelection {
        #[ts(optional = nullable)]
        seasons: Option<Items>,
        #[ts(optional = nullable)]
        preferred_season_id: Option<String>,
        #[ts(optional = nullable)]
        watch_state: Option<NextEpisodeResult>,
        #[ts(optional = nullable)]
        watch_pending: Option<bool>,
        #[ts(optional = nullable)]
        provisional: Option<bool>,
    },
    /// Les saisons voisines à préparer.
    #[serde(rename = "adjacentSeasons", rename_all = "camelCase")]
    AdjacentSeasons {
        #[ts(optional = nullable)]
        seasons: Option<Items>,
        #[ts(optional = nullable)]
        season_id: Option<String>,
    },
    /// La note globale de cartes, et les séries dont il faut lire la note.
    #[serde(rename = "cardRatings", rename_all = "camelCase")]
    CardRatings {
        items: Items,
        #[ts(optional = nullable)]
        scope: Option<CardRatingScope>,
        #[ts(optional = nullable)]
        series_ratings: Option<BTreeMap<String, f64>>,
    },
    /// Sous quelle identité des titres se notent.
    #[serde(rename = "ratingIdentities", rename_all = "camelCase")]
    RatingIdentities {
        items: Items,
        /// La clé TMDB de la série des ÉPISODES de la liste.
        #[ts(optional = nullable)]
        series_tmdb_id: Option<f64>,
    },
    /// Les images de cartes : vignette, affiche, logo.
    #[serde(rename = "cardImages", rename_all = "camelCase")]
    CardImages {
        items: Items,
        #[ts(optional = nullable)]
        poster_mode: Option<PosterImageMode>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WatchStatusView {
    pub status: WatchStatus,
    pub progress_percent: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpisodeCode {
    pub padded: String,
    pub dot: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeriesWatchState {
    pub next: NextEpisodeResult,
    pub target: SeriesPlayTarget,
    pub label: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardRatings {
    pub ratings: Vec<CardRating>,
    pub missing_series_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RatingIdentityView {
    pub tmdb_id: Option<f64>,
    pub identity: Option<RatingIdentity>,
    /// L'identité d'un épisode, si la clé de sa série est donnée.
    pub episode_identity: Option<RatingIdentity>,
    /// La clé de la note (`movie:603:0:0`), de l'identité du titre sinon de l'épisode.
    pub key: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CardImages {
    pub banner: Option<ResolvedCardImage>,
    pub poster: Option<ResolvedCardImage>,
    pub logo: Option<ResolvedLogoImage>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum DetailAnswer {
    #[serde(rename = "watchStatus")]
    WatchStatus(Vec<WatchStatusView>),
    #[serde(rename = "formatPosition")]
    FormatPosition(String),
    #[serde(rename = "episodeCode")]
    EpisodeCode(EpisodeCode),
    #[serde(rename = "seriesWatchState")]
    SeriesWatchState(SeriesWatchState),
    #[serde(rename = "seriesPlayTarget")]
    SeriesPlayTarget(SeriesPlayTarget),
    #[serde(rename = "seasonSelection")]
    SeasonSelection(SeasonSelection),
    #[serde(rename = "adjacentSeasons")]
    AdjacentSeasons(Vec<String>),
    #[serde(rename = "cardRatings")]
    CardRatings(CardRatings),
    #[serde(rename = "ratingIdentities")]
    RatingIdentities(Vec<RatingIdentityView>),
    #[serde(rename = "cardImages")]
    CardImages(Vec<CardImages>),
}

pub fn handle(intent: DetailIntent) -> DetailAnswer {
    use DetailIntent as I;
    match intent {
        I::WatchStatus { items } => DetailAnswer::WatchStatus(
            items
                .iter()
                .map(|item| WatchStatusView {
                    status: get_watch_status(item.user_data.as_ref()),
                    progress_percent: get_progress_percent(item),
                })
                .collect(),
        ),
        I::FormatPosition { ticks } => DetailAnswer::FormatPosition(format_position(ticks)),
        I::EpisodeCode { season, episode } => DetailAnswer::EpisodeCode(EpisodeCode {
            padded: format_episode_code_padded(season, episode),
            dot: format_episode_code_dot(season, episode),
        }),
        I::SeriesWatchState { episodes } => {
            let next = get_next_episode(&episodes);
            DetailAnswer::SeriesWatchState(SeriesWatchState {
                target: series_play_target(Some(&next)),
                label: get_next_episode_label(&next),
                next,
            })
        }
        I::SeriesPlayTarget { result } => DetailAnswer::SeriesPlayTarget(series_play_target(result.as_ref())),
        I::SeasonSelection {
            seasons,
            preferred_season_id,
            watch_state,
            watch_pending,
            provisional,
        } => DetailAnswer::SeasonSelection(resolve_season_selection(&SeasonSelectionInput {
            seasons: seasons.as_deref(),
            preferred_season_id: preferred_season_id.as_deref(),
            watch_state: watch_state.as_ref(),
            watch_pending: watch_pending == Some(true),
            provisional: provisional != Some(false),
        })),
        I::AdjacentSeasons { seasons, season_id } => {
            DetailAnswer::AdjacentSeasons(adjacent_season_ids(seasons.as_deref(), season_id.as_deref()))
        }
        I::CardRatings {
            items,
            scope,
            series_ratings,
        } => {
            let scope = scope.unwrap_or_default();
            let known = series_ratings.as_ref();
            DetailAnswer::CardRatings(CardRatings {
                ratings: items.iter().map(|item| card_rating_for(item, scope, known)).collect(),
                missing_series_ids: missing_series_rating_ids(&items, scope, known),
            })
        }
        I::RatingIdentities { items, series_tmdb_id } => DetailAnswer::RatingIdentities(
            items
                .iter()
                .map(|item| {
                    let identity = rating_identity_for_item(item);
                    let episode_identity = episode_rating_identity_for(item, series_tmdb_id);
                    RatingIdentityView {
                        tmdb_id: tmdb_id_for_item(item),
                        key: identity.as_ref().or(episode_identity.as_ref()).map(rating_key),
                        identity,
                        episode_identity,
                    }
                })
                .collect(),
        ),
        I::CardImages { items, poster_mode } => DetailAnswer::CardImages(
            items
                .iter()
                .map(|item| CardImages {
                    banner: resolve_banner_image(item),
                    poster: resolve_poster_image(item, poster_mode.unwrap_or_default()),
                    logo: resolve_logo_image(item),
                })
                .collect(),
        ),
    }
}
