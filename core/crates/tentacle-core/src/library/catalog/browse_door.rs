//! Ce que la porte rend de la navigation d'une bibliothèque (`library.*`) :
//! l'état de sa grille lu dans l'adresse, un geste appliqué, l'adresse écrite,
//! et ce que l'écran en tire (la requête du catalogue, les filtres posés).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::browse::{BrowseGesture, BrowseState, active_count, apply, catalog_filters, parse_query, serialize_query};
use super::posed::{PosedFilter, posed};
use super::query::CatalogFilters;
use crate::context::CoreContext;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryBrowseIntent")]
pub enum BrowseIntent {
    /// L'état de la grille lu dans l'adresse de la page (`?q=…&genres=…`).
    #[serde(rename = "browseParse")]
    Parse { query: String },
    /// Un geste appliqué ; rend l'état ET l'adresse à poser (en remplaçant l'entrée courante).
    #[serde(rename = "browseApply")]
    Apply {
        state: Box<BrowseState>,
        gesture: BrowseGesture,
        /// L'adresse courante : ses autres paramètres sont gardés.
        #[serde(default)]
        base: String,
    },
    /// Ce que l'écran en tire : la requête du catalogue (avec les codes Jellyfin
    /// des langues choisies), le nombre de filtres posés.
    #[serde(rename = "browseView")]
    View {
        state: Box<BrowseState>,
        #[ts(optional = nullable)]
        audio_languages: Option<Vec<String>>,
        #[ts(optional = nullable)]
        subtitle_languages: Option<Vec<String>>,
    },
}

/// Un geste appliqué : le nouvel état et son adresse.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryBrowseApplied")]
pub struct Applied {
    pub state: BrowseState,
    pub query: String,
    /// Les filtres posés, un par pastille.
    pub posed: Vec<PosedFilter>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryBrowseView")]
pub struct View {
    pub catalog: CatalogFilters,
    pub active_count: u32,
    pub has_active_filters: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export, rename = "LibraryBrowseAnswer")]
pub enum BrowseAnswer {
    #[serde(rename = "browseParse")]
    Parse(Box<BrowseState>),
    #[serde(rename = "browseApply")]
    Apply(Box<Applied>),
    #[serde(rename = "browseView")]
    View(Box<View>),
}

/// L'année civile (UTC) d'un instant : la borne d'une plage d'années ouverte vers aujourd'hui.
pub fn year_of(now_ms: i64) -> i64 {
    // Jours depuis 1970 → année civile (algorithme de Hinnant).
    let days = now_ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month = (5 * doy + 2) / 153;
    let month = if month < 10 { month + 3 } else { month - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}

pub fn handle(context: &CoreContext, intent: BrowseIntent) -> BrowseAnswer {
    match intent {
        BrowseIntent::Parse { query } => BrowseAnswer::Parse(Box::new(parse_query(&query))),
        BrowseIntent::Apply { state, gesture, base } => {
            let state = apply(&state, gesture);
            let query = serialize_query(&state, &base);
            let posed = posed(&state);
            BrowseAnswer::Apply(Box::new(Applied { state, query, posed }))
        }
        BrowseIntent::View {
            state,
            audio_languages,
            subtitle_languages,
        } => {
            let count = active_count(&state);
            BrowseAnswer::View(Box::new(View {
                catalog: catalog_filters(&state, audio_languages, subtitle_languages, year_of(context.now_ms())),
                active_count: count,
                has_active_filters: count > 0,
            }))
        }
    }
}
