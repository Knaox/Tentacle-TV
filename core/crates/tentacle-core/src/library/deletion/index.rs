//! CE QUE CE COMPTE PEUT SUPPRIMER, titre par titre — `CanDelete`, que
//! Jellyfin calcule pour le compte du jeton. Portage à l'identique de
//! `packages/api-client/src/libraryDelete/deletableIndex.ts`.
//!
//! Deux relevés, champs minimaux (aucune image) :
//! - la bibliothèque ENTIÈRE, avec les filtres et le tri de la grille : c'est
//!   sur elle que « tout sélectionner » porte, pas sur la page chargée ;
//! - une liste d'identifiants (résultats de la recherche, fiche d'un titre).
//!
//! ⚠️ Le relevé d'une bibliothèque garde `EnableUserData=true`, comme la
//! grille : Jellyfin ne remplit `RecursiveItemCount` d'un dossier QUE dans le
//! calcul des données de visionnage. Sans lui, chaque série paraissait vide.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::JellyfinError;
use crate::library::catalog::query::{CatalogFilters, catalog_filter_params, catalog_item_types};
use crate::library::remote::fetch::Remote;

const INDEX_PAGE: usize = 500;
/// Une bibliothèque de plus de 50 000 titres s'arrête là : rien n'est supposé au-delà.
const INDEX_PAGES_MAX: usize = 100;
const IDS_CHUNK: usize = 100;

/// Un titre relevé : ce que la sélection et la confirmation en disent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeletableEntry {
    pub id: String,
    pub name: String,
    /// `Movie`, `Series`, `Season`, `Episode`… — une série emporte ses saisons et épisodes.
    pub r#type: String,
    pub can_delete: bool,
}

/// Les titres relevés, dans l'ordre de la grille (ou des identifiants donnés).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeletableIndex {
    pub entries: Vec<DeletableEntry>,
}

impl DeletableIndex {
    pub fn get(&self, id: &str) -> Option<&DeletableEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn deletable(&self, id: &str) -> bool {
        self.get(id).is_some_and(|entry| entry.can_delete)
    }

    pub fn order(&self) -> Vec<&str> {
        self.entries.iter().map(|entry| entry.id.as_str()).collect()
    }
}

#[derive(Serialize, Deserialize)]
struct RawItem {
    #[serde(rename = "Id", default)]
    id: String,
    #[serde(rename = "Name", default)]
    name: Option<String>,
    #[serde(rename = "Type", default)]
    r#type: Option<String>,
    #[serde(rename = "RecursiveItemCount", default)]
    recursive_item_count: Option<i64>,
    #[serde(rename = "CanDelete", default)]
    can_delete: Option<bool>,
}

#[derive(Serialize, Deserialize)]
struct RawPage {
    #[serde(rename = "Items", default)]
    items: Vec<RawItem>,
    #[serde(rename = "TotalRecordCount", default)]
    total: Option<i64>,
}

fn entry_of(item: RawItem) -> DeletableEntry {
    DeletableEntry {
        id: item.id,
        name: item.name.unwrap_or_default(),
        r#type: item.r#type.unwrap_or_default(),
        can_delete: item.can_delete == Some(true),
    }
}

/// Le chemin d'une page du relevé d'une bibliothèque filtrée.
pub fn library_index_path(user_id: &str, library_id: &str, filters: &CatalogFilters, page: usize) -> String {
    format!(
        "/Users/{user_id}/Items?ParentId={library_id}&SortBy={}&SortOrder={}&IncludeItemTypes={}&Recursive=true\
         &Fields=CanDelete,RecursiveItemCount&ExcludeLocationTypes=Virtual&IsMissing=false&EnableImages=false\
         &Limit={INDEX_PAGE}&StartIndex={}&EnableTotalRecordCount=true&EnableUserData=true{}",
        filters.sort_by.as_deref().unwrap_or("DateCreated"),
        filters.sort_order.as_deref().unwrap_or("Descending"),
        catalog_item_types(filters),
        page * INDEX_PAGE,
        catalog_filter_params(filters),
    )
}

/// Le relevé d'une bibliothèque filtrée, page après page.
pub async fn library_index(
    remote: &Remote,
    library_id: &str,
    filters: &CatalogFilters,
) -> Result<DeletableIndex, JellyfinError> {
    let mut index = DeletableIndex::default();
    for page in 0..INDEX_PAGES_MAX {
        let path = library_index_path(&remote.user_id, library_id, filters, page);
        let raw: RawPage = remote.get(&path, &[]).await?;
        let (count, total) = (raw.items.len(), raw.total.unwrap_or(0));
        for item in raw.items {
            // Même règle que la grille : une série sans épisode n'y paraît pas.
            if item.r#type.as_deref() == Some("Series") && item.recursive_item_count.unwrap_or(0) == 0 {
                continue;
            }
            if index.get(&item.id).is_none() {
                index.entries.push(entry_of(item));
            }
        }
        if count < INDEX_PAGE || ((page + 1) * INDEX_PAGE) as i64 >= total {
            break;
        }
    }
    Ok(index)
}

/// Le relevé de titres nommés, par paquets, dans l'ordre donné.
pub async fn ids_index(remote: &Remote, ids: &[String]) -> Result<DeletableIndex, JellyfinError> {
    let mut found: Vec<DeletableEntry> = Vec::new();
    for chunk in ids.chunks(IDS_CHUNK) {
        let path = format!(
            "/Users/{}/Items?Ids={}&Fields=CanDelete&EnableImages=false&EnableUserData=false",
            remote.user_id,
            chunk.join(",")
        );
        let raw: RawPage = remote.get(&path, &[]).await?;
        for item in raw.items {
            // `Map.set` : un titre rendu deux fois garde sa dernière lecture.
            found.retain(|entry| entry.id != item.id);
            found.push(entry_of(item));
        }
    }
    let entries = ids
        .iter()
        .filter_map(|id| found.iter().find(|entry| entry.id == *id).cloned())
        .collect();
    Ok(DeletableIndex { entries })
}
