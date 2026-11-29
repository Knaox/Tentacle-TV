//! Sur la porte : les ADRESSES de média fabriquées par le moteur — une image
//! d'un titre, une planche de vignettes — d'après la route de la session.
//! ⚠️ En direct, elles portent le jeton : jamais journalisées.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::address::{MediaAddressing, MediaImageRequest, is_path_id};
use crate::playback::trickplay::{TrickplaySelection, get_trickplay_tile};
use crate::playback::url::StreamUrlOptions;

/// La vignette d'un instant : la planche à charger et la case à y montrer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlaybackTrickplayFrame {
    /// L'adresse de la planche (JPEG). ⚠️ En direct, elle porte le jeton.
    pub url: String,
    /// Le décalage de la case dans la planche, en pixels.
    pub x: f64,
    pub y: f64,
    /// La taille d'une vignette, et celle de la planche entière.
    pub width: f64,
    pub height: f64,
    pub sheet_width: f64,
    pub sheet_height: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum PlaybackAddressIntent {
    /// L'image `imageType` (`Primary`, `Backdrop`, `Logo`, `Thumb`…) d'un
    /// titre ; `null` : un type ou un identifiant refusé.
    #[serde(rename = "mediaImageUrl", rename_all = "camelCase")]
    MediaImageUrl {
        item_id: String,
        image_type: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        request: Option<MediaImageRequest>,
    },
    /// La planche de vignettes `tileIndex` à la largeur `width`.
    #[serde(rename = "trickplayTileUrl", rename_all = "camelCase")]
    TrickplayTileUrl {
        item_id: String,
        media_source_id: String,
        width: f64,
        tile_index: f64,
    },
    /// L'adresse d'un flux qu'un lecteur fabrique lui-même (Android TV), bâtie
    /// d'après la route de la session. ⚠️ Elle porte le jeton : jamais journalisée.
    #[serde(rename = "streamAddress", rename_all = "camelCase")]
    StreamAddress {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        options: Option<Box<StreamUrlOptions>>,
    },
    /// La vignette de l'instant `positionMs` (la barre de lecture au survol),
    /// d'après la largeur retenue par la séance (`watchItem` › `trickplay`).
    #[serde(rename = "trickplayFrame", rename_all = "camelCase")]
    TrickplayFrame {
        item_id: String,
        selection: TrickplaySelection,
        position_ms: f64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum PlaybackAddressAnswer {
    #[serde(rename = "mediaImageUrl")]
    MediaImageUrl(Option<String>),
    #[serde(rename = "trickplayTileUrl")]
    TrickplayTileUrl(String),
    #[serde(rename = "trickplayFrame")]
    TrickplayFrame(PlaybackTrickplayFrame),
    #[serde(rename = "streamAddress")]
    StreamAddress(String),
}

pub fn handle(context: &CoreContext, intent: PlaybackAddressIntent) -> Result<PlaybackAddressAnswer, Refusal> {
    let addressing = MediaAddressing::of(context)?;
    Ok(match intent {
        PlaybackAddressIntent::MediaImageUrl {
            item_id,
            image_type,
            request,
        } => PlaybackAddressAnswer::MediaImageUrl(addressing.image_url(
            &item_id,
            &image_type,
            &request.unwrap_or_default(),
        )),
        PlaybackAddressIntent::TrickplayTileUrl {
            item_id,
            media_source_id,
            width,
            tile_index,
        } => {
            if !is_path_id(&item_id) || !is_path_id(&media_source_id) {
                return Err(Refusal("invalid_item_id"));
            }
            PlaybackAddressAnswer::TrickplayTileUrl(addressing.trickplay_tile_url(
                &item_id,
                &media_source_id,
                width,
                tile_index,
            ))
        }
        PlaybackAddressIntent::StreamAddress { item_id, options } => {
            if !is_path_id(&item_id) {
                return Err(Refusal("invalid_item_id"));
            }
            PlaybackAddressAnswer::StreamAddress(addressing.stream_url(&item_id, &options.unwrap_or_default()))
        }
        PlaybackAddressIntent::TrickplayFrame {
            item_id,
            selection,
            position_ms,
        } => {
            if !is_path_id(&item_id) || !is_path_id(&selection.media_source_id) {
                return Err(Refusal("invalid_item_id"));
            }
            let info = &selection.info;
            let tile = get_trickplay_tile(position_ms, info);
            PlaybackAddressAnswer::TrickplayFrame(PlaybackTrickplayFrame {
                url: addressing.trickplay_tile_url(
                    &item_id,
                    &selection.media_source_id,
                    selection.width,
                    tile.tile_index,
                ),
                x: tile.x_in_tile,
                y: tile.y_in_tile,
                width: info.width,
                height: info.height,
                sheet_width: info.width * info.tile_width,
                sheet_height: info.height * info.tile_height,
            })
        }
    })
}
