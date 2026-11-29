//! Une ENTRÉE du catalogue local, réduite à ce que ses règles lisent
//! (`DownloadListEntry`, `core/listing.ts`) — et les petites règles de
//! JavaScript dont le tri dépend.
//!
//! ⚠️ `status` et `kind` sont des valeurs de la base (`complete`,
//! `downloading`… ; `movie`, `episode`) : elles ne se renomment pas.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineCatalogEntry {
    pub item_id: String,
    pub status: String,
    pub kind: Option<String>,
    pub title: Option<String>,
    pub series_name: Option<String>,
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    /// Numéros d'épisode et de saison : regroupement et tri du catalogue local.
    pub index_number: Option<f64>,
    pub parent_index_number: Option<f64>,
    pub runtime_ticks: Option<f64>,
    /// Progression locale du compte : la coche « vu » et la barre des vignettes.
    pub played: bool,
    pub position_ticks: f64,
    /// Date d'ajout du fichier (epoch MILLISECONDES).
    pub created_at: f64,
    /// Dernière écriture de la progression (epoch MILLISECONDES), `null` sans lecture.
    pub last_played_at: Option<f64>,
    /// Tout le reste de la ligne, rendu tel quel : les règles n'y touchent pas.
    #[serde(flatten)]
    #[ts(skip)]
    pub rest: BTreeMap<String, serde_json::Value>,
}

impl OfflineCatalogEntry {
    pub(super) fn is_episode(&self) -> bool {
        self.kind.as_deref() == Some("episode")
    }

    pub(super) fn is_complete(&self) -> bool {
        self.status == "complete"
    }

    pub(super) fn title_or_empty(&self) -> &str {
        self.title.as_deref().unwrap_or("")
    }
}

/// `Number.MAX_SAFE_INTEGER` : la place d'un numéro absent — à la fin.
pub(super) const LAST: f64 = 9_007_199_254_740_991.0;

/// Ce que `Array.prototype.sort` fait du nombre rendu par un comparateur :
/// négatif, avant ; positif, après ; zéro ou NaN, à égalité.
pub(super) fn sort_order(difference: f64) -> Ordering {
    if difference < 0.0 {
        Ordering::Less
    } else if difference > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// Une chaîne « vraie » de JavaScript : présente et non vide.
pub(super) fn truthy(text: Option<&str>) -> Option<&str> {
    text.filter(|text| !text.is_empty())
}

/// La fin de `list.slice(0, end)` : un `end` négatif compte depuis la fin, un
/// NaN vaut 0, une fraction est tronquée.
pub(super) fn slice_end(length: usize, end: f64) -> usize {
    let end = if end.is_nan() { 0.0 } else { end.trunc() };
    // Exact : une liste n'a jamais 2^53 entrées.
    #[allow(clippy::cast_precision_loss)]
    let length_f = length as f64;
    let bound = if end < 0.0 {
        (length_f + end).max(0.0)
    } else {
        end.min(length_f)
    };
    // `bound` est un entier de 0 à `length`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bound = bound as usize;
    bound
}
