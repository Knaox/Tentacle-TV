//! Sur la porte : la SÉANCE de lecture d'un titre — ce que l'écran du lecteur
//! montre avant d'ouvrir le flux (titres, pistes et adresses de sous-titres,
//! affiche, reprise, épisodes voisins).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accounts::library_prefs::{OpeningTracks, opening_tracks};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::local_server::local_image;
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
        /// Le résumé de chaque épisode avec lui.
        #[serde(default)]
        overviews: bool,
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

/// Ce que l'ouverture d'un titre attend, au plus, des préférences de pistes du serveur Tentacle
/// (trois lectures de front puis `/resolve`) : un serveur qui ne répond plus ne retient pas la
/// lecture — passé ce délai, les pistes de Jellyfin restent, comme sans préférence. Chaque requête
/// a sinon 15 s (`host/http.rs`).
const OPENING_TRACKS_BUDGET_MS: u64 = 2_500;

/// Le titre à lire, ses pistes d'ouverture choisies ; hors ligne, ses images gardées.
pub async fn watch_item(context: &CoreContext, item_id: &str) -> Result<WatchItem, Refusal> {
    let mut item = load_watch_item(context, item_id).await?;
    if crate::connectivity::offline_now(context) {
        localize_watch_item(context, &mut item);
    } else if let Ok(Some(tracks)) = context
        .timers
        .timeout(OPENING_TRACKS_BUDGET_MS, opening_tracks(context, item_id, &item.item))
        .await
    {
        apply_opening_tracks(&mut item, tracks);
    }
    Ok(item)
}

pub async fn handle(context: &CoreContext, intent: PlaybackWatchIntent) -> Result<PlaybackWatchAnswer, Refusal> {
    Ok(match intent {
        PlaybackWatchIntent::WatchItem { item_id } => {
            PlaybackWatchAnswer::WatchItem(Box::new(watch_item(context, &item_id).await?))
        }
        PlaybackWatchIntent::WatchEpisodes {
            series_id,
            season_id,
            playing_item_id,
            playing_season_id,
            overviews,
        } => {
            let mut panel = load_episodes_panel(
                context,
                &series_id,
                season_id.as_deref(),
                &playing_item_id,
                playing_season_id.as_deref(),
                overviews,
            )
            .await?;
            if crate::connectivity::offline_now(context) {
                for row in &mut panel.episodes {
                    row.image_url = local_image(context, &row.item_id, "Primary");
                }
            }
            PlaybackWatchAnswer::WatchEpisodes(Box::new(panel))
        }
    })
}

/// Les pistes d'ouverture que les préférences Tentacle du compte choisissent (retours du 05/12) :
/// elles remplacent celles que Jellyfin propose d'après SON profil. Un sous-titre `-1` : aucun,
/// voulu ; rien de dit sur les sous-titres : ceux de Jellyfin restent.
pub fn apply_opening_tracks(item: &mut WatchItem, tracks: OpeningTracks) {
    if let Some(audio) = tracks.audio_index {
        item.default_audio_index = Some(audio);
    }
    if let Some(subtitle) = tracks.subtitle_index {
        item.default_subtitle_index = Some(subtitle);
    }
}

/// Hors ligne, les images de la séance sont celles que l'appareil GARDE (le décor de la série d'un
/// épisode, son logo, la vignette d'un voisin), jamais une adresse du serveur (contrat du hors ligne, 4I).
fn localize_watch_item(context: &CoreContext, item: &mut WatchItem) {
    let decor = item.series_id.clone().unwrap_or_else(|| item.item_id.clone());
    item.poster_url =
        local_image(context, &decor, "Backdrop").or_else(|| local_image(context, &item.item_id, "Primary"));
    // Le logo GARDÉ avec le titre (celui de sa série pour un épisode, `offline/photo/parts.rs`) ;
    // aucun : le titre s'écrit (L-4).
    item.logo_url = local_image(context, &item.item_id, "Logo").or_else(|| local_image(context, &decor, "Logo"));
    for episode in [&mut item.previous_episode, &mut item.next_episode]
        .into_iter()
        .flatten()
    {
        episode.image_url = local_image(context, &episode.item_id, "Primary");
    }
}
