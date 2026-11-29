//! Ce que la porte rend du contrat `search`, de la présence d'une extension
//! et de sa navigation (`extensions.*`) : une intention par règle, du nom de
//! la règle TypeScript qu'elle remplace.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::navigation::{
    NavigationDoc, is_plugin_nav_hidden, merge_navigation, normalize_nav_label, read_navigation_doc,
    read_navigation_route,
};
use super::search::{
    ExternalKind, SearchPerson, SearchProvider, collection_provider_url, is_plugin_active, person_provider_url,
    provider_accepts, provider_url, search_providers, short_plugin_name,
};
use super::search_read::{
    ExternalSearchItem, ExternalSearchResult, LibraryTwin, finalize_external_result, read_external_response,
    without_library_twins,
};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ExtSearchIntent {
    ShortPluginName {
        name: String,
    },
    /// Les sources de recherche, d'après la liste de `/api/plugins/active`.
    SearchProviders {
        #[ts(type = "Array<unknown>")]
        plugins: Vec<Value>,
        lang: String,
        fallback_label: String,
    },
    ProviderAccepts {
        provider: Box<SearchProvider>,
        kind: Option<ExternalKind>,
    },
    ProviderUrl {
        provider: Box<SearchProvider>,
        query: String,
        lang: String,
        limit: u32,
        kind: Option<ExternalKind>,
    },
    PersonProviderUrl {
        provider: Box<SearchProvider>,
        person: SearchPerson,
        lang: String,
        limit: u32,
    },
    CollectionProviderUrl {
        provider: Box<SearchProvider>,
        collection_id: i64,
        lang: String,
        limit: u32,
    },
    ReadExternalResponse {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
        provider: Box<SearchProvider>,
    },
    FinalizeExternalResult {
        result: Option<Box<ExternalSearchResult>>,
        updates: u32,
    },
    WithoutLibraryTwins {
        items: Vec<ExternalSearchItem>,
        library: Vec<LibraryTwin>,
    },
    /// « Le plugin est présent ET activé ».
    IsPluginActive {
        #[ts(type = "Array<unknown>")]
        plugins: Vec<Value>,
        plugin_id: String,
    },
    ReadNavigationRoute {
        #[serde(default)]
        #[ts(type = "unknown")]
        manifest: Value,
    },
    NormalizeNavLabel {
        #[serde(default)]
        #[ts(type = "unknown")]
        value: Value,
    },
    ReadNavigationDoc {
        #[serde(default)]
        #[ts(type = "unknown")]
        raw: Value,
    },
    IsPluginNavHidden {
        #[serde(default)]
        #[ts(type = "unknown")]
        nav: Value,
    },
    MergeNavigation {
        #[ts(type = "Array<unknown>")]
        nav_items: Vec<Value>,
        doc: Option<NavigationDoc>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum ExtSearchAnswer {
    ShortPluginName(String),
    SearchProviders(Vec<SearchProvider>),
    ProviderAccepts(bool),
    ProviderUrl(String),
    PersonProviderUrl(Option<String>),
    CollectionProviderUrl(Option<String>),
    ReadExternalResponse(Option<Box<ExternalSearchResult>>),
    FinalizeExternalResult(Option<Box<ExternalSearchResult>>),
    WithoutLibraryTwins(Vec<ExternalSearchItem>),
    IsPluginActive(bool),
    ReadNavigationRoute(Option<String>),
    NormalizeNavLabel(Option<String>),
    ReadNavigationDoc(Option<NavigationDoc>),
    IsPluginNavHidden(bool),
    MergeNavigation(#[ts(type = "Array<unknown>")] Vec<Value>),
}

pub fn handle(intent: ExtSearchIntent) -> ExtSearchAnswer {
    use ExtSearchAnswer as A;
    use ExtSearchIntent as I;
    match intent {
        I::ShortPluginName { name } => A::ShortPluginName(short_plugin_name(&name)),
        I::SearchProviders {
            plugins,
            lang,
            fallback_label,
        } => A::SearchProviders(search_providers(&plugins, &lang, &fallback_label)),
        I::ProviderAccepts { provider, kind } => A::ProviderAccepts(provider_accepts(&provider, kind)),
        I::ProviderUrl {
            provider,
            query,
            lang,
            limit,
            kind,
        } => A::ProviderUrl(provider_url(&provider, &query, &lang, limit, kind)),
        I::PersonProviderUrl {
            provider,
            person,
            lang,
            limit,
        } => A::PersonProviderUrl(person_provider_url(&provider, &person, &lang, limit)),
        I::CollectionProviderUrl {
            provider,
            collection_id,
            lang,
            limit,
        } => A::CollectionProviderUrl(collection_provider_url(&provider, collection_id, &lang, limit)),
        I::ReadExternalResponse { raw, provider } => {
            A::ReadExternalResponse(read_external_response(Some(&raw), &provider).map(Box::new))
        }
        I::FinalizeExternalResult { result, updates } => {
            A::FinalizeExternalResult(finalize_external_result(result.map(|result| *result), updates).map(Box::new))
        }
        I::WithoutLibraryTwins { items, library } => A::WithoutLibraryTwins(without_library_twins(&items, &library)),
        I::IsPluginActive { plugins, plugin_id } => A::IsPluginActive(is_plugin_active(&plugins, &plugin_id)),
        I::ReadNavigationRoute { manifest } => A::ReadNavigationRoute(read_navigation_route(Some(&manifest))),
        I::NormalizeNavLabel { value } => A::NormalizeNavLabel(normalize_nav_label(Some(&value))),
        I::ReadNavigationDoc { raw } => A::ReadNavigationDoc(read_navigation_doc(Some(&raw))),
        I::IsPluginNavHidden { nav } => A::IsPluginNavHidden(is_plugin_nav_hidden(&nav)),
        I::MergeNavigation { nav_items, doc } => A::MergeNavigation(merge_navigation(&nav_items, doc.as_ref())),
    }
}
