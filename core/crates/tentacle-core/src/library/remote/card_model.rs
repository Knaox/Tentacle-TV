//! UNE CARTE prête à dessiner (`CardModel`) : ses marqueurs, ses images et
//! leurs adresses, son avancement, sa qualité, sa légende, et ce que l'écran
//! en tire sans rien décider (code d'épisode, requête de la fiche).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::account::list_target_id;
use crate::jellyfin::JellyfinClient;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::{CardImageSizes, LOGO_QUALITY, card_image_url, halo_image_url, logo_image_url};
use crate::library::cards::markers::{
    CardMarkerInput, CardMarkerLabelPart, CardMarkers, card_marker_label_parts, is_empty_card_markers,
    resolve_card_markers,
};
use crate::library::cards::quality::{QualityBadge, quality_badges_of};
use crate::library::detail::images::{
    PosterImageMode, ResolvedCardImage, ResolvedLogoImage, resolve_banner_image, resolve_logo_image,
    resolve_poster_image,
};
use crate::library::detail::ratings::CardRatingScope;
use crate::library::detail::watch_state::{
    WatchStatus, format_episode_code_padded, get_progress_percent, get_watch_status,
};
use crate::library::home::latest::{LatestAdditionsPart, latest_additions_caption, latest_additions_detail_query};

/// Une carte prête à dessiner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardModel {
    /// La clé de la carte dans sa rangée (l'identifiant du titre, `id~2` pour un doublon).
    pub key: String,
    /// Le titre, gestes en vol compris.
    pub item: MediaItem,
    pub markers: CardMarkers,
    /// Rien à marquer : aucun rendu, aucun calque.
    pub markers_empty: bool,
    pub marker_label_parts: Vec<CardMarkerLabelPart>,
    /// Le titre que le favori et Ma liste visent (la série d'un épisode).
    pub list_target_id: String,
    pub banner: Option<ResolvedCardImage>,
    pub poster: Option<ResolvedCardImage>,
    pub logo: Option<ResolvedLogoImage>,
    /// Leurs adresses, aux tailles demandées (`imageSizes`) ; `null` sans elles.
    pub banner_url: Option<String>,
    pub poster_url: Option<String>,
    pub logo_url: Option<String>,
    /// La source du halo d'une bannière tirée de cette carte (bibliothèque, listes) : sa bannière
    /// réduite à 128 de large ; `null` sans bannière ou sans tailles demandées.
    pub banner_halo_url: Option<String>,
    pub watch_status: WatchStatus,
    pub progress_percent: f64,
    /// `null` : le titre ne porte pas ses flux (à lire au focus).
    pub quality_badges: Option<Vec<QualityBadge>>,
    /// Ce qu'une carte des « Derniers ajouts » dit apporter.
    pub latest_caption: Option<Vec<LatestAdditionsPart>>,
    /// « S01E02 » d'un épisode (`formatEpisodeCode`, style `padded`).
    pub episode_code: Option<String>,
    /// Ce que l'adresse de la fiche porte en plus (`?season=…` : la saison du
    /// dernier ajout d'une carte regroupée) ; vide sinon.
    pub detail_query: String,
    /// La durée du titre en mots (« 1h 42min », `formatDuration`) : la légende d'une vignette
    /// 16:9 ; `null` sans durée connue. `default` : une réponse d'avant se relit encore.
    #[serde(default)]
    pub runtime_label: Option<String>,
    /// L'image de REPRISE d'un titre entamé (`useResumeFrame`) : la vignette trickplay de sa
    /// position ; `null` sans reprise ou sans planches. `default` : une réponse d'avant se relit.
    #[serde(default)]
    pub resume_frame: Option<CardResumeFrame>,
}

/// La vignette de la position de reprise : une CASE d'une planche trickplay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CardResumeFrame {
    /// L'adresse de la planche (par la route de la session).
    pub url: String,
    /// La planche compte `columns` × `rows` vignettes.
    pub columns: f64,
    pub rows: f64,
    /// La case de la vignette (indices depuis zéro).
    pub col: f64,
    pub row: f64,
}

/// `resolveResumeSprite` puis `buildTrickplayTileUrl` : la planche et la case de la position de
/// reprise du titre ; rien sans position, sans planches ou sans source.
pub(crate) fn resume_frame_of(item: &MediaItem, jellyfin: &JellyfinClient) -> Option<CardResumeFrame> {
    use crate::playback::address::MediaAddressing;
    use crate::playback::trickplay::{TrickplayManifest, resolve_resume_sprite};
    let position = item.user_data.as_ref()?.playback_position_ticks? as f64;
    let manifest: TrickplayManifest =
        serde_json::from_value(serde_json::to_value(item.trickplay.as_ref()?).ok()?).ok()?;
    let source = item
        .media_sources
        .as_ref()
        .and_then(|sources| sources.first())
        .and_then(|source| source.id.clone());
    let sprite = resolve_resume_sprite(Some(&manifest), position, source.as_deref())?;
    let info = sprite.selection.info;
    let url = MediaAddressing::from_access(jellyfin.access().clone()).trickplay_tile_url(
        &item.id,
        &sprite.selection.media_source_id,
        sprite.selection.width,
        sprite.tile_index,
    );
    Some(CardResumeFrame {
        url,
        columns: info.tile_width,
        rows: info.tile_height,
        col: sprite.col,
        row: sprite.row,
    })
}

/// Comment dessiner les cartes d'une liste.
#[derive(Clone, Copy, Debug, Default)]
pub struct CardOptions {
    pub rating_scope: CardRatingScope,
    pub poster_mode: PosterImageMode,
    pub image_sizes: Option<CardImageSizes>,
}

/// Ce que le cœur sait d'un titre au moment de dessiner sa carte.
pub struct CardFacts<'a> {
    pub key: String,
    pub item: &'a MediaItem,
    /// Le titre avec les gestes en vol.
    pub shown: MediaItem,
    pub community_rating: Option<f64>,
    pub in_watchlist: Option<bool>,
    pub is_favorite: Option<bool>,
}

pub fn card_model(facts: CardFacts<'_>, options: &CardOptions, jellyfin: &JellyfinClient) -> CardModel {
    let CardFacts { key, item, shown, .. } = facts;
    let markers = resolve_card_markers(&CardMarkerInput {
        community_rating: facts.community_rating,
        user_score: None,
        in_watchlist: facts.in_watchlist,
        is_favorite: facts.is_favorite,
        device: None,
        item: shown.clone(),
    });
    let banner = resolve_banner_image(item);
    let poster = resolve_poster_image(item, options.poster_mode);
    let logo = resolve_logo_image(item);
    let sizes = options.image_sizes;
    let url = |image: Option<&ResolvedCardImage>, height: fn(&CardImageSizes) -> u32| {
        sizes
            .zip(image)
            .map(|(sizes, image)| card_image_url(jellyfin, image, height(&sizes), sizes.quality))
    };
    CardModel {
        key,
        markers_empty: is_empty_card_markers(&markers),
        marker_label_parts: card_marker_label_parts(&markers),
        markers,
        list_target_id: list_target_id(item).to_owned(),
        banner_url: url(banner.as_ref(), |sizes| sizes.banner_height),
        poster_url: url(poster.as_ref(), |sizes| sizes.poster_height),
        logo_url: sizes
            .zip(logo.as_ref())
            .map(|(sizes, logo)| logo_image_url(jellyfin, logo, sizes.logo_height, Some(LOGO_QUALITY))),
        banner_halo_url: sizes
            .zip(banner.as_ref())
            .map(|(_, image)| halo_image_url(jellyfin, &image.id, image.r#type, image.tag.as_deref())),
        banner,
        poster,
        logo,
        watch_status: get_watch_status(shown.user_data.as_ref()),
        progress_percent: get_progress_percent(&shown),
        quality_badges: quality_badges_of(item),
        latest_caption: latest_additions_caption(item),
        episode_code: (item.r#type == "Episode")
            .then(|| format_episode_code_padded(item.parent_index_number, item.index_number)),
        detail_query: latest_additions_detail_query(item),
        runtime_label: crate::library::remote::hero_text::format_duration(item.run_time_ticks),
        resume_frame: resume_frame_of(item, jellyfin),
        item: shown,
    }
}
