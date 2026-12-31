//! UNE LISTE DE TITRES, telle que sa page la montre (`octave.listPage`) — une playlist, « Titres likés » : ses rangées
//! prêtes dans l'ordre du compte, attentes et suggestions à leur place, son total, ses tris, ses filtres, et ce que ce
//! compte y peut. Une seule demande ; la recherche et le filtre (`listShown`) ne rendent que des noms de rangées.
//!
//! Un tri (`listSortBy`), un glisser (`listMoveRow`) rendent la page recomposée de ce que le moteur tient : l'ordre change
//! avant que le serveur l'ait su, et la file d'envoi le lui porte, sans réseau compris.

mod change;
mod compose;
pub mod facts;
mod read;
mod seen;
mod stats;
#[cfg(test)]
mod tests;
mod told;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::list_order::{MUSIC_LIST_SORT_KEYS, default_direction, parse_list_key};
use super::outbox_driver;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::entity::EntityLength;

pub use compose::{Facts, playlist_of};
pub(crate) use facts::forget;

const INVALID: Refusal = Refusal("octave_invalid_input");

/// L'attente d'une rangée (`ListRow.pending`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListRowWait")]
pub struct RowWait {
    pub operation_id: String,
    pub failed: bool,
    /// Ce que l'extension en dit.
    pub note: Option<String>,
}

/// Une rangée SUGGÉRÉE par « Enrichir » : elle n'est pas dans la playlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListRowSuggestion")]
pub struct RowSuggestion {
    pub id: String,
    /// La clé du titre qu'elle suit ; `null` : en tête.
    pub after: Option<String>,
    pub plays: i32,
    pub keep_offline: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListRow")]
pub struct ListPageRow {
    /// La clé de la RANGÉE : l'entrée d'une playlist, le titre, une attente, une suggestion.
    pub row_key: String,
    /// `MusicTrack`, prêt à dessiner (`octave/rows`).
    #[ts(type = "Record<string, unknown>")]
    pub track: Value,
    pub pending: Option<RowWait>,
    pub entry_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suggestion: Option<RowSuggestion>,
}

/// « Enrichir », pour la barre et la feuille de la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListEnrich")]
pub struct ListEnrich {
    /// La bascule se montre.
    pub offered: bool,
    pub enabled: bool,
    pub preparing: bool,
    /// Après combien d'écoutes une suggestion se garde hors ligne ; `null` : jamais.
    pub keep_after_plays: Option<i32>,
    /// Combien sont intercalées.
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListPage")]
pub struct ListPage {
    /// « liked », ou `playlist:<id>`.
    pub key: String,
    /// `MusicPlaylist`, sans ses titres, ses droits posés (`lists/people.rs`) ; `null` : « Titres likés ».
    #[ts(type = "Record<string, unknown> | null")]
    pub playlist: Option<Value>,
    /// Dans l'ordre montré, suggestions comprises.
    pub rows: Vec<ListPageRow>,
    /// Les rangs des titres de la liste dans l'ordre de leur source, sans les suggestions.
    pub natural: Vec<usize>,
    /// Ce que « garder sur l'appareil » garde : les mêmes, et les suggestions assez écoutées.
    pub kept: Vec<usize>,
    /// Ses titres, attentes comprises.
    pub total: usize,
    pub duration_ms: f64,
    /// La même, en heures et en minutes ; `null` : inconnue.
    #[serde(default)]
    pub length: Option<EntityLength>,
    /// Toute la liste est là : ranger attend la fin.
    pub complete: bool,
    /// Le serveur garde l'ordre de cette liste : ses tris, ses filtres, son glisser.
    pub ordered: bool,
    pub sort: String,
    pub direction: String,
    /// Les deux sens du tri choisi, celui d'office d'abord ; vide : un ordre à soi n'en a pas.
    pub directions: Vec<String>,
    pub sorts: Vec<String>,
    pub filters: Vec<String>,
    pub enrich: Option<ListEnrich>,
}

/// La liste cherchée ou filtrée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveListShown")]
pub struct ListShown {
    /// Les clés des rangées montrées, dans l'ordre.
    pub rows: Vec<String>,
    /// Combien de titres de la liste (sans les suggestions).
    pub count: usize,
    /// Le filtre appliqué : celui choisi, « all » s'il n'a pas de sens ici.
    pub filter: String,
    /// Pourquoi le glisser n'est pas possible : « search », « filter ».
    pub block: Option<String>,
}

fn list_key(key: &str) -> Result<String, Refusal> {
    parse_list_key(&json!(key)).ok_or(INVALID)
}

pub async fn list_page(context: &CoreContext, key: &str) -> Result<ListPage, Refusal> {
    let key = list_key(key)?;
    read::read(context, &key).await?.page(context, &key).await
}

pub async fn list_shown(
    context: &CoreContext,
    key: &str,
    query: &str,
    filter: Option<&str>,
) -> Result<ListShown, Refusal> {
    let key = list_key(key)?;
    let facts = match facts::held(context, &key) {
        Some(held) => held,
        None => read::read(context, &key).await?,
    };
    facts.shown(context, &key, query, filter).await
}

/// La page telle qu'elle est tenue, sans rien redemander.
async fn page_now(context: &CoreContext, key: &str) -> Result<ListPage, Refusal> {
    let facts = facts::held(context, key).ok_or(Refusal("unreachable"))?;
    facts.page(context, key).await
}

/// Un tri choisi ; sans `direction`, son sens d'office (le même tri touché de nouveau garde le sien). Rend la page rangée.
pub async fn list_sort_by(
    context: &CoreContext,
    key: &str,
    sort: &str,
    direction: Option<&str>,
) -> Result<ListPage, Refusal> {
    let key = list_key(key)?;
    let known = facts::held(context, &key).and_then(|facts| facts.prefs);
    let Some(mut prefs) = known.filter(|_| MUSIC_LIST_SORT_KEYS.contains(&sort)) else {
        return Err(INVALID);
    };
    prefs.direction = match direction {
        Some(direction @ ("asc" | "desc")) => direction.to_owned(),
        Some(_) => return Err(INVALID),
        None if prefs.sort == sort => prefs.direction,
        None => default_direction(sort).to_owned(),
    };
    prefs.sort = sort.to_owned();
    read::keep_prefs(context, &key, prefs, None).await?;
    page_now(context, &key).await
}

/// Un glisser : la rangée `row_key` à la place `to` parmi les titres montrés. Le tri passe à « Personnalisé » ; l'ordre d'une
/// playlist à soi seul devient aussi celui de Jellyfin. Rend la page rangée.
pub async fn list_move_row(context: &CoreContext, key: &str, row_key: &str, to: usize) -> Result<ListPage, Refusal> {
    let key = list_key(key)?;
    let facts = facts::held(context, &key).ok_or(Refusal("unreachable"))?;
    if let Some(told) = facts.moved(context, &key, row_key, to).await? {
        let jellyfin = playlist_of(&key).filter(|_| facts.orders_jellyfin() && !told.jellyfin.entry_ids.is_empty());
        let order = jellyfin.map(|id| {
            json!({ "kind": "playlistOrder", "playlistId": id, "entryIds": told.jellyfin.entry_ids,
                "keys": told.jellyfin.keys, "base": told.jellyfin.base })
        });
        read::keep_prefs(context, &key, told.prefs, Some(told.base)).await?;
        if let Some(order) = order {
            outbox_driver::send(context, &order).await?;
        }
    }
    page_now(context, &key).await
}
