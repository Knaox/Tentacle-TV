//! LE FILTRE DE PLATEFORMES de « Pour vous » (`RecoFiltersMenu.tsx`, `useRecoFilter.ts`) : le
//! bouton « Filtres » et son panneau — les familles de plateformes présentes dans la région du
//! serveur, leur logo, la sélection (multiple), « Toutes les plateformes ». La sélection est un
//! réglage du COMPTE gardé par le serveur (`providerFilter` de `/api/preferences/reco`) ; c'est le
//! SERVEUR qui filtre la page, strictement. Sans serveur Tentacle : pas de filtre (refusé).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::features::FOR_YOU;
use super::platform_families::{Provider as RegionalProvider, platform_catalog};
use super::reco_query::normalize_provider_filter;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::session::{Provider, TentacleError};

const PROVIDERS_PATH: &str = "/api/tmdb/watch-providers";
const SETTINGS_PATH: &str = "/api/preferences/reco";
const TMDB_LOGO: &str = "https://image.tmdb.org/t/p/w92";

/// Une plateforme du panneau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoPlatform")]
pub struct RecoPlatform {
    pub key: String,
    /// Nom de marque, jamais traduit.
    pub label: String,
    /// L'id TMDB principal de la famille : la valeur choisie.
    pub id: f64,
    /// Le logo (adresse TMDB) ; `None` : l'écran dessine l'initiale.
    #[ts(optional = nullable)]
    pub logo_url: Option<String>,
    pub active: bool,
}

/// Le panneau : les plateformes, et combien sont choisies (le compteur du bouton).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoFilters")]
pub struct RecoFilters {
    pub platforms: Vec<RecoPlatform>,
    pub active_count: f64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DirectoryEntry {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    logo_path: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Directory {
    #[serde(default)]
    providers: Vec<DirectoryEntry>,
    #[serde(default)]
    logos: BTreeMap<String, String>,
}

fn served(context: &CoreContext) -> Result<(), Refusal> {
    match context.capabilities.provider_of(&FOR_YOU, context) {
        Some(Provider::Tentacle) => Ok(()),
        Some(_) => Err(Refusal("unavailable")),
        None => Err(Refusal("no_session")),
    }
}

/// Les réglages reco du compte (le corps `settings` de la réponse du serveur).
async fn settings(context: &CoreContext) -> Result<Value, Refusal> {
    let stored = context.tentacle()?.get::<Value>(SETTINGS_PATH).await?;
    Ok(stored
        .get("settings")
        .cloned()
        .unwrap_or(Value::Object(Default::default())))
}

fn selected_of(settings: &Value) -> Vec<i64> {
    let ids: Vec<f64> = settings
        .get("providerFilter")
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    normalize_provider_filter(Some(&ids))
}

/// Le panneau, d'après l'annuaire et une sélection.
fn view(directory: &Directory, selected: &[i64]) -> RecoFilters {
    let logos: BTreeMap<i64, String> = directory
        .logos
        .iter()
        .filter_map(|(id, path)| Some((id.parse().ok()?, path.clone())))
        .collect();
    let regional: Vec<RegionalProvider<'_>> = directory
        .providers
        .iter()
        .map(|p| RegionalProvider {
            id: p.id,
            name: &p.name,
            logo: p.logo_path.as_deref(),
        })
        .collect();
    let platforms: Vec<RecoPlatform> = platform_catalog(&regional, &logos)
        .into_iter()
        .map(|entry| RecoPlatform {
            key: entry.family.key.to_owned(),
            label: entry.family.label.to_owned(),
            id: entry.family.ids[0] as f64,
            logo_url: entry.logo.map(|path| format!("{TMDB_LOGO}{path}")),
            active: selected.contains(&entry.family.ids[0]),
        })
        .collect();
    let active_count = platforms.iter().filter(|p| p.active).count() as f64;
    RecoFilters {
        platforms,
        active_count,
    }
}

/// La sélection retenue (vide sans serveur, ou illisible) : la page la demande au serveur.
pub async fn provider_filter(context: &CoreContext) -> Vec<i64> {
    if served(context).is_err() {
        return Vec::new();
    }
    settings(context).await.map(|s| selected_of(&s)).unwrap_or_default()
}

/// Le panneau des filtres.
pub async fn reco_filters(context: &CoreContext) -> Result<RecoFilters, Refusal> {
    served(context)?;
    // Sans clé TMDB l'annuaire est vide (ou refusé) : toutes les familles, sans logo.
    let directory = context
        .tentacle()?
        .get::<Directory>(PROVIDERS_PATH)
        .await
        .unwrap_or_default();
    Ok(view(&directory, &selected_of(&settings(context).await?)))
}

/// Une plateforme choisie ou retirée (`toggleFamily`) ; `None` : toutes (la sélection vidée).
/// Le réglage est relu avant d'être écrit (les autres champs restent ceux du serveur).
pub async fn toggle_reco_platform(context: &CoreContext, id: Option<f64>) -> Result<RecoFilters, Refusal> {
    served(context)?;
    let mut stored = settings(context).await?;
    let mut selected = selected_of(&stored);
    match id.map(|id| id as i64) {
        Some(id) if selected.contains(&id) => selected.retain(|known| *known != id),
        Some(id) => selected.push(id),
        None => selected.clear(),
    }
    let ids: Vec<f64> = selected.iter().map(|id| *id as f64).collect();
    let selected = normalize_provider_filter(Some(&ids));
    if let Value::Object(fields) = &mut stored {
        fields.remove("vigieAvailable");
        fields.insert("providerFilter".to_owned(), serde_json::json!(selected));
    }
    let server = context.tentacle()?;
    let request = server.request(HttpMethod::Put, SETTINGS_PATH, &[]).json(&stored);
    server
        .send(request, SETTINGS_PATH)
        .await
        .map_err(|error: TentacleError| Refusal::from(error))?;
    let directory = server.get::<Directory>(PROVIDERS_PATH).await.unwrap_or_default();
    Ok(view(&directory, &selected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_marks_the_chosen_families_and_counts_them() {
        let directory: Directory = serde_json::from_str(
            r#"{"providers":[{"id":8,"name":"Netflix","logoPath":"/n.jpg"},{"id":337,"name":"Disney Plus","logoPath":null}],"logos":{"337":"/d.jpg"}}"#,
        )
        .unwrap();
        let filters = view(&directory, &[337]);
        assert_eq!(filters.platforms.len(), 2);
        assert_eq!(
            filters.platforms[1].logo_url.as_deref(),
            Some("https://image.tmdb.org/t/p/w92/d.jpg")
        );
        assert!(filters.platforms[1].active && !filters.platforms[0].active);
        assert_eq!(filters.active_count, 1.0);
    }

    #[test]
    fn the_saved_filter_reads_from_the_server_settings() {
        let settings = serde_json::json!({ "providerFilter": [337, 8, 8, -1] });
        assert_eq!(selected_of(&settings), vec![8, 337]);
        assert!(selected_of(&serde_json::json!({})).is_empty());
    }
}
