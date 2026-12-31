//! LA RECHERCHE HORS BIBLIOTHÈQUE, demandée par une app sans couche HTTP à
//! elle (`useExternalSearch` d'api-client, à l'identique) : une question par
//! extension qui sait chercher (contrat `search`), à côté de celle de la
//! bibliothèque. Une extension peut répondre VITE avec ce qu'elle a et le
//! dire (`complete: false`) : l'app repasse alors quelques fois, à courts
//! intervalles — c'est le moteur qui dit quand (`retry_ms`) et jusqu'à quand.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::active::active_plugins;
use crate::context::CoreContext;
use crate::extensions::search::{
    ExternalKind, SearchPerson, person_provider_url, provider_accepts, provider_url, search_providers,
};
use crate::extensions::search_read::{
    ExternalSearchItem, ExternalSearchResult, LibraryTwin, REFETCH_MS, finalize_external_result,
    read_external_response, without_library_twins,
};
use crate::extensions::titles::{title_key, title_media_type};
use crate::host::HttpMethod;

/// Deux lettres : en dessous, une recherche hors bibliothèque n'a pas de sens.
pub const MIN_QUERY: usize = 2;

/// Ce qu'une passe de recherche rend : les sections à montrer, et s'il faut repasser.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchPass")]
pub struct ExternalSearchPass {
    /// Les sections qui ont quelque chose à dire, sans ce que la bibliothèque montre déjà.
    pub results: Vec<ExternalSearchResult>,
    /// Il existe au moins une extension capable de chercher ce type : sinon, rien à afficher du tout.
    pub available: bool,
    /// Une réponse sera relue : la section va s'étoffer, l'écran lui garde sa place.
    pub settling: bool,
    /// Dans combien de temps repasser (avec `updates + 1`) ; `null` : c'est fini.
    pub retry_ms: Option<u32>,
}

/// Ce titre et sa clé, quand l'extension a donné de quoi le reconnaître.
fn keyed(item: ExternalSearchItem) -> ExternalSearchItem {
    ExternalSearchItem {
        key: (item.tmdb_id).map(|id| title_key(title_media_type(item.kind.as_str()), id)),
        ..item
    }
}

fn search_most() -> u32 {
    18
}

fn person_most() -> u32 {
    40
}

/// Les mots d'une recherche hors bibliothèque.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSearchAsk")]
pub struct ExternalSearchAsk {
    pub query: String,
    /// La langue de l'interface (deux lettres) : les extensions répondent dans celle-ci.
    pub lang: String,
    /// Les titres demandés à chaque extension.
    #[serde(default = "search_most")]
    #[ts(optional, as = "Option<u32>")]
    pub limit: u32,
    /// Seulement ce type de titre (onglet « Films », bibliothèque de séries).
    #[serde(default)]
    #[ts(optional)]
    pub kind: Option<ExternalKind>,
    /// Le nom de la section quand le manifeste n'en donne pas.
    pub fallback_label: String,
    /// Les réponses déjà reçues pour cette recherche (0 à la première passe).
    #[serde(default)]
    pub updates: u32,
    /// Ce que la bibliothèque a déjà rendu : jamais proposé une seconde fois.
    #[serde(default)]
    pub library: Vec<LibraryTwin>,
}

pub async fn external_search(context: &CoreContext, ask: &ExternalSearchAsk) -> ExternalSearchPass {
    let query = ask.query.trim();
    let plugins = active_plugins(context).await;
    let providers: Vec<_> = search_providers(&plugins, &ask.lang, &ask.fallback_label)
        .into_iter()
        .filter(|provider| provider_accepts(provider, ask.kind))
        .collect();
    let mut pass = ExternalSearchPass {
        available: !providers.is_empty(),
        ..ExternalSearchPass::default()
    };
    if query.chars().count() < MIN_QUERY {
        return pass;
    }
    let Ok(client) = context.tentacle() else {
        return pass;
    };
    for provider in providers {
        let url = provider_url(&provider, query, &ask.lang, ask.limit, ask.kind);
        let path = url.split('?').next().unwrap_or_default().to_owned();
        // Une extension qui ne répond pas se tait : les autres sections viennent quand même.
        let Ok(response) = client.send(client.request(HttpMethod::Get, &url, &[]), &path).await else {
            continue;
        };
        let read = read_external_response(response.json::<Value>().as_ref(), &provider);
        let Some(mut result) = finalize_external_result(read, ask.updates) else {
            continue;
        };
        pass.settling |= !result.complete;
        result.items = without_library_twins(&result.items, &ask.library)
            .into_iter()
            .filter(|item| ask.kind.is_none_or(|kind| item.kind == kind))
            .map(keyed)
            .collect();
        if !result.items.is_empty() {
            pass.results.push(result);
        }
    }
    // Réponse incomplète : on repasse vite, mais pas indéfiniment (`finalize_external_result`).
    pass.retry_ms = pass.settling.then_some(REFETCH_MS as u32);
    pass
}

/// Les mots de la filmographie hors bibliothèque d'une personne.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtFilmographyAsk")]
pub struct ExternalFilmographyAsk {
    pub person: SearchPerson,
    pub lang: String,
    #[serde(default = "person_most")]
    #[ts(optional, as = "Option<u32>")]
    pub limit: u32,
    pub fallback_label: String,
    /// Ce que la bibliothèque a déjà d'elle : jamais proposé une seconde fois.
    #[serde(default)]
    pub library: Vec<LibraryTwin>,
}

/// La filmographie hors bibliothèque d'une personne (`useExternalFilmography`) : une question par
/// extension qui la déclare (`search.person`). Une réponse y est définitive : on ne repasse pas.
pub async fn external_filmography(context: &CoreContext, ask: &ExternalFilmographyAsk) -> ExternalSearchPass {
    let plugins = active_plugins(context).await;
    let providers: Vec<_> = search_providers(&plugins, &ask.lang, &ask.fallback_label)
        .into_iter()
        .filter(|provider| provider.person_path.is_some())
        .collect();
    let mut pass = ExternalSearchPass {
        available: !providers.is_empty(),
        ..ExternalSearchPass::default()
    };
    if ask.person.name.trim().is_empty() {
        return pass;
    }
    let Ok(client) = context.tentacle() else {
        return pass;
    };
    for provider in providers {
        let Some(url) = person_provider_url(&provider, &ask.person, &ask.lang, ask.limit) else {
            continue;
        };
        let path = url.split('?').next().unwrap_or_default().to_owned();
        let Ok(response) = client.send(client.request(HttpMethod::Get, &url, &[]), &path).await else {
            continue;
        };
        let Some(mut result) = read_external_response(response.json::<Value>().as_ref(), &provider) else {
            continue;
        };
        result.items = without_library_twins(&result.items, &ask.library)
            .into_iter()
            .map(keyed)
            .collect();
        if !result.items.is_empty() {
            pass.results.push(result);
        }
    }
    pass
}
