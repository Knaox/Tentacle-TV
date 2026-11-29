//! Ce que la porte rend du catalogue d'une bibliothèque (`library.*`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::query::{
    CatalogFilters, CatalogPage, catalog_count_path, catalog_filter_params, catalog_item_types, catalog_next_page,
    catalog_page, catalog_page_path,
};
use crate::jellyfin::models::MediaItem;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum CatalogIntent {
    /// La requête d'une page du catalogue, et celle qui en compte les titres.
    #[serde(rename = "catalogRequest", rename_all = "camelCase")]
    CatalogRequest {
        user_id: String,
        library_id: String,
        /// En boîte : la variante ne pèse pas sur toutes les intentions.
        #[serde(default)]
        filters: Box<CatalogFilters>,
        #[ts(optional = nullable, type = "number")]
        page_start: Option<i64>,
    },
    /// Ce qu'on garde d'une réponse de Jellyfin.
    #[serde(rename = "catalogPage", rename_all = "camelCase")]
    CatalogPage {
        items: Vec<MediaItem>,
        #[ts(type = "number")]
        total_record_count: i64,
    },
    /// Où commence la page suivante (`null` : tout est chargé).
    #[serde(rename = "catalogNextPage", rename_all = "camelCase")]
    CatalogNextPage {
        /// En boîte : la variante ne pèse pas sur toutes les intentions.
        #[serde(default)]
        filters: Box<CatalogFilters>,
        #[ts(type = "number")]
        total: i64,
        #[ts(type = "Array<number>")]
        server_counts: Vec<i64>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CatalogRequest {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub item_types: crate::wire::FixedStr,
    pub filter_params: String,
    pub page_path: String,
    pub count_path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum CatalogAnswer {
    #[serde(rename = "catalogRequest")]
    CatalogRequest(CatalogRequest),
    #[serde(rename = "catalogPage")]
    CatalogPage(CatalogPage),
    #[serde(rename = "catalogNextPage")]
    CatalogNextPage(#[ts(type = "number | null")] Option<i64>),
}

pub fn handle(intent: CatalogIntent) -> CatalogAnswer {
    match intent {
        CatalogIntent::CatalogRequest {
            user_id,
            library_id,
            filters,
            page_start,
        } => CatalogAnswer::CatalogRequest(CatalogRequest {
            item_types: catalog_item_types(&filters),
            filter_params: catalog_filter_params(&filters),
            page_path: catalog_page_path(&user_id, &library_id, &filters, page_start),
            count_path: catalog_count_path(&user_id, &library_id, &filters),
        }),
        CatalogIntent::CatalogPage {
            items,
            total_record_count,
        } => CatalogAnswer::CatalogPage(catalog_page(items, total_record_count)),
        CatalogIntent::CatalogNextPage {
            filters,
            total,
            server_counts,
        } => CatalogAnswer::CatalogNextPage(catalog_next_page(&filters, total, &server_counts)),
    }
}
