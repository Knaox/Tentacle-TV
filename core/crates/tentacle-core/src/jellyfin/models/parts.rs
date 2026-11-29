//! Les petites pièces d'un titre : chapitres, vignettes, liens, personnes,
//! studios, et ce qu'une carte regroupée des « Derniers ajouts » apporte.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use super::lenient::{self, jellyfin_model};

jellyfin_model! {
    pub struct ChapterInfo {
        #[ts(type = "number")]
        "StartPositionTicks" => start_position_ticks: i64,
        "Name" => name: String,
    }
}

jellyfin_model! {
    /// Une largeur du manifeste Trickplay (Jellyfin 10.9+).
    pub struct TrickplayInfo {
        "Width" => width: i32,
        "Height" => height: i32,
        "TileWidth" => tile_width: i32,
        "TileHeight" => tile_height: i32,
        "ThumbnailCount" => thumbnail_count: i32,
        /// L'intervalle entre deux images, en millisecondes.
        "Interval" => interval: i32,
        "Bandwidth" => bandwidth: i32,
    }
}

/// Clé extérieure : l'identifiant de la source ; clé intérieure : la largeur.
pub type TrickplayManifest = BTreeMap<String, BTreeMap<String, TrickplayInfo>>;

jellyfin_model! {
    pub struct ExternalUrl {
        "Name" => name: String,
        "Url" => url: String,
    }
}

jellyfin_model! {
    /// Une bande-annonce distante (quasi toujours YouTube).
    pub struct RemoteTrailer {
        "Url" => url: String,
        "Name" => name: String,
    }
}

jellyfin_model! {
    pub struct Studio {
        "Name" => name: String,
        "Id" => id: String,
    }
}

jellyfin_model! {
    pub struct Person {
        "Name" => name: String,
        "Id" => id: String,
        "Role" => role: String,
        "Type" => r#type: String,
        "PrimaryImageTag" => primary_image_tag: String,
    }
}

/// Ce qu'une carte REGROUPÉE des « Derniers ajouts » apporte de neuf — champ
/// propre à Tentacle, jamais rendu par Jellyfin (`latestAdditionsTypes.ts`).
/// Tous ses champs sont TOUJOURS rendus : `null` y a un sens (« pas de date »,
/// « pas de saison »), un client d'aujourd'hui le lit tel quel.
#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "PascalCase")]
#[ts(export)]
pub struct LatestAdditions {
    pub episode_count: i32,
    /// Les saisons concernées, par numéro croissant (0 : les spéciaux).
    pub season_numbers: Vec<i32>,
    /// Les saisons arrivées ELLES-MÊMES, par numéro croissant.
    pub new_season_numbers: Vec<i32>,
    pub new_series: bool,
    /// La date (ISO 8601) de l'ajout le plus récent du groupe.
    pub latest_date: Option<String>,
    pub latest_season_id: Option<String>,
    pub latest_season_number: Option<i32>,
}

impl<'de> Deserialize<'de> for LatestAdditions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = lenient::object(deserializer)?;
        Ok(Self {
            episode_count: lenient::take(&mut fields, "EpisodeCount").unwrap_or_default(),
            season_numbers: lenient::take(&mut fields, "SeasonNumbers").unwrap_or_default(),
            new_season_numbers: lenient::take(&mut fields, "NewSeasonNumbers").unwrap_or_default(),
            new_series: lenient::take(&mut fields, "NewSeries").unwrap_or_default(),
            latest_date: lenient::take(&mut fields, "LatestDate"),
            latest_season_id: lenient::take(&mut fields, "LatestSeasonId"),
            latest_season_number: lenient::take(&mut fields, "LatestSeasonNumber"),
        })
    }
}
