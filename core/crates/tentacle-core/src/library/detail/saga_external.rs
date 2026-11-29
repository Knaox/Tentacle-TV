//! LES VOLETS ABSENTS d'une saga — `useExternalCollection` (api-client) : une question par extension
//! qui déclare la route des sagas (`search.collection`), au nom du compte ; chacune rend ses titres
//! dans sa grammaire de recherche (`read_external_response`). Une extension muette, une réponse
//! illisible : rien d'elle, jamais une erreur — la saga garde ses volets de la bibliothèque.
use serde_json::Value;

use crate::context::CoreContext;
use crate::extensions::remote::active::active_plugins;
use crate::extensions::search::{collection_provider_url, search_providers};
use crate::extensions::search_read::{ExternalSearchItem, read_external_response};
use crate::host::HttpMethod;

/// Les volets demandés à chaque extension (`limit = 20` du web).
const LIMIT: u32 = 20;

/// Par extension (son identifiant), les volets absents de la saga `collection_id`.
pub(super) async fn absent_parts(
    context: &CoreContext,
    collection_id: i64,
    lang: &str,
) -> Vec<(String, Vec<ExternalSearchItem>)> {
    let plugins = active_plugins(context).await;
    // Le nom de la section ne sert pas ici : aucun repli à traduire.
    let providers = search_providers(&plugins, lang, "")
        .into_iter()
        .filter(|provider| provider.collection_path.is_some());
    let Ok(client) = context.tentacle() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for provider in providers {
        let Some(url) = collection_provider_url(&provider, collection_id, lang, LIMIT) else {
            continue;
        };
        let path = url.split('?').next().unwrap_or_default().to_owned();
        let Ok(response) = client.send(client.request(HttpMethod::Get, &url, &[]), &path).await else {
            continue;
        };
        let Some(result) = read_external_response(response.json::<Value>().as_ref(), &provider) else {
            continue;
        };
        if !result.items.is_empty() {
            found.push((provider.plugin_id.clone(), result.items));
        }
    }
    found
}
