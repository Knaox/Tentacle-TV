//! Sur la porte : la SÉANCE de lecture d'un titre — ce que l'écran du lecteur
//! montre avant d'ouvrir le flux (titres, pistes et adresses de sous-titres,
//! affiche, reprise, épisodes voisins).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::watch::{EpisodesPanel, WatchItem, load_episodes_panel, load_watch_item};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackWatchIntent {
    /// Refus : `invalid_item_id`, `no_session`, `not_found`, `forbidden`, `unreachable`.
    #[serde(rename = "watchItem", rename_all = "camelCase")]
    WatchItem { item_id: String },
    /// Le panneau « Épisodes » : les saisons de la série, les épisodes de `seasonId` (sinon ceux de
    /// la saison en lecture). Refus : `invalid_item_id`, `no_session`, `not_found`, `forbidden`, `unreachable`.
    #[serde(rename = "watchEpisodes", rename_all = "camelCase")]
    WatchEpisodes {
        series_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        season_id: Option<String>,
        playing_item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        playing_season_id: Option<String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackWatchAnswer {
    #[serde(rename = "watchItem")]
    WatchItem(Box<WatchItem>),
    #[serde(rename = "watchEpisodes")]
    WatchEpisodes(Box<EpisodesPanel>),
}

pub async fn handle(context: &CoreContext, intent: PlaybackWatchIntent) -> Result<PlaybackWatchAnswer, Refusal> {
    Ok(match intent {
        PlaybackWatchIntent::WatchItem { item_id } => {
            PlaybackWatchAnswer::WatchItem(Box::new(load_watch_item(context, &item_id).await?))
        }
        PlaybackWatchIntent::WatchEpisodes {
            series_id,
            season_id,
            playing_item_id,
            playing_season_id,
        } => PlaybackWatchAnswer::WatchEpisodes(Box::new(
            load_episodes_panel(
                context,
                &series_id,
                season_id.as_deref(),
                &playing_item_id,
                playing_season_id.as_deref(),
            )
            .await?,
        )),
    })
}
