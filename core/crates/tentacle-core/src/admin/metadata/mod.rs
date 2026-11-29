//! Admin › Métadonnées (`AdminMetadata.tsx`, `tmdbKey.ts`, `countryOptions.ts`,
//! `TrailersCard.tsx`) : la clé TMDB du serveur (état, test, pose, retrait), le
//! pays des plateformes de streaming, la source des bandes-annonces. Les
//! refus du serveur deviennent l'avis à dire (ton et clé de l'espace
//! `adminMetadata`) ; la clé tapée n'est gardée nulle part ici.

mod countries;
mod fanout;
mod notices;
mod page;
mod region_preview;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use fanout::{FanoutView, fanout_view};
pub use notices::{MetadataNotice, save_notice, test_notice, tmdb_key_hint};
pub use page::{metadata_action, read_metadata_page};
pub use region_preview::{RegionPlatform, RegionPreview, read_region_preview};

/// Les pays qui répondent à une saisie (`filterCountryOptions`) : le code exact d'abord, puis le
/// meilleur score de recherche (nom de l'interface ou anglais) ; une saisie vide garde tout.
pub fn filter_country_options(options: &[CountryOption], query: &str) -> Vec<CountryOption> {
    use crate::library::search::text::search_score;
    let q = query.trim();
    if q.is_empty() {
        return options.to_vec();
    }
    let code = q.to_uppercase();
    let mut scored: Vec<(i64, usize)> = options
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let score = if o.code == code {
                i64::MAX
            } else {
                search_score(&o.name, q).max(search_score(&o.english_name, q))
            };
            (score, i)
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, i)| options[i].clone()).collect()
}

/// L'état de la clé TMDB.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminTmdbKeyState")]
pub struct TmdbKeyState {
    pub configured: bool,
    /// `env` (variable du serveur, intouchable ici), `db`, ou `null`.
    pub source: Option<String>,
    pub last4: Option<String>,
}

/// Un pays proposé pour les plateformes de streaming.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminCountryOption")]
pub struct CountryOption {
    pub code: String,
    /// Le nom dans la langue de l'interface (le code si inconnu).
    pub name: String,
    /// Le nom anglais : « germany » trouve l'Allemagne dans une interface française.
    pub english_name: String,
    /// Les plateformes que TMDB y référence ; `null` : couverture inconnue (pas de clé).
    pub providers: Option<u32>,
}

/// Une source de bandes-annonces (`normal`, ou en pause jusqu'à `until`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminTrailerSource")]
pub struct TrailerSource {
    pub label: String,
    pub paused: bool,
    /// Fin de la pause (ms UTC).
    pub until: Option<i64>,
    /// `bot`, `limit`, `errors` (clé `trailersReason_<…>`).
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminTrailersView")]
pub struct TrailersView {
    pub allocine: bool,
    pub allocine_available: bool,
    /// La langue du serveur, nommée (« anglais ») ; `null` : inconnue.
    pub language_name: Option<String>,
    pub sources: Vec<TrailerSource>,
}

/// La page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminMetadataPage")]
pub struct MetadataPage {
    pub tmdb: TmdbKeyState,
    /// Le pays enregistré (« FR » par défaut).
    pub watch_region: String,
    /// Les pays, rangés par nom ; couverts seulement quand TMDB les a dits.
    pub countries: Vec<CountryOption>,
    pub covered: bool,
    /// `null` : serveur sans `trailers.catalog`.
    pub trailers: Option<TrailersView>,
    /// Le calcul des recommandations de tous les comptes (`fanout`) : absent = rien à dire. Additif.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fanout: Option<FanoutView>,
}

/// Les gestes de la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "AdminMetadataAction")]
pub enum MetadataAction {
    /// Tester une clé (la saisie, ou celle en place) — rien n'est enregistré.
    TestKey { key: Option<String> },
    /// Poser (ou, vide, retirer) la clé.
    SaveKey { key: String },
    /// Le pays des plateformes.
    SaveRegion { region: String },
    /// AlloCiné pour les bandes-annonces.
    SetAllocine { enabled: bool },
}
