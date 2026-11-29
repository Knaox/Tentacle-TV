//! Ce qui fait UNE saison, du point de vue de l'utilisateur : son NUMÉRO.
//!
//! Portage à l'identique de `catalog/seasonKey.ts` (offline-core). Pas son
//! identifiant : une même saison peut en porter plusieurs côté Jellyfin —
//! mesuré sur Naruto, dont la saison 3 existe en deux entités de 56 épisodes
//! au total. Grouper par identifiant affichait deux lignes « Saison 3 », et
//! cocher l'une n'en décochait que la moitié. Le numéro manque (épisodes hors
//! saison) : on retombe sur l'identifiant, faute de mieux.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::js_number::js_number_string;

/// Un épisode, réduit à ce que la clé lit (champs de Jellyfin).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineSeasonKeyEpisode {
    pub parent_index_number: Option<f64>,
    pub season_id: Option<String>,
}

pub fn season_key(episode: &OfflineSeasonKeyEpisode) -> String {
    match episode.parent_index_number {
        Some(number) => format!("n{}", js_number_string(number)),
        None => episode.season_id.clone().unwrap_or_else(|| "n?".to_owned()),
    }
}
