//! RETIRER des rangées d'une playlist, et savoir les REMETTRE — `octave/lists/removalPlan.ts` (« Annuler » de
//! l'avis : un geste, jamais une confirmation) :
//! - une entrée Jellyfin retient sa place parmi les entrées Jellyfin (les attentes intercalées n'y comptent pas) ;
//! - une attente (titre hors bibliothèque) retient sa demande : son titre externe, sa position voulue, son doublon ;
//! - remettre les entrées dans l'ordre CROISSANT de leur place reconstruit la liste telle qu'elle était.
//!
//! Les titres traversent tels quels (`MusicTrack`) : la règle n'en lit que l'élément Jellyfin et le titre externe.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// L'attente d'une rangée (`ListRow.pending`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveRemovalRowPending")]
pub struct RowPending {
    pub operation_id: String,
}

/// Une rangée de la liste (`ListRow`) : sa clé, son titre, son entrée Jellyfin ou son attente.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveRemovalRow")]
pub struct RemovalRow {
    pub row_key: String,
    #[ts(type = "unknown")]
    pub track: Value,
    pub pending: Option<RowPending>,
    pub entry_id: Option<String>,
}

/// Un geste en attente de l'extension (`PendingMusicItem`), ce que la règle en lit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/", rename = "OctaveRemovalPending")]
pub struct RemovalPending {
    pub operation_id: String,
    pub external_id: Option<String>,
    pub position: Option<i64>,
    pub duplicate: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveEntryRemoval")]
pub struct EntryRemoval {
    pub entry_id: String,
    /// L'élément Jellyfin à réinsérer ; `None` : rien à remettre.
    pub item_id: Option<String>,
    pub position: i64,
    #[ts(type = "unknown")]
    pub track: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveWaitRemoval")]
pub struct WaitRemoval {
    pub operation_id: String,
    pub external_id: Option<String>,
    /// La position voulue à l'origine ; `None` : à la fin.
    pub position: Option<i64>,
    pub duplicate: bool,
    #[ts(type = "unknown")]
    pub track: Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveRemovalPlan")]
pub struct RemovalPlan {
    pub entries: Vec<EntryRemoval>,
    pub waits: Vec<WaitRemoval>,
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

/// `removalPlan` : ce que retirer les rangées `keys` demande, et de quoi les remettre.
pub fn removal_plan(rows: &[RemovalRow], keys: &[String], pending: &[RemovalPending]) -> RemovalPlan {
    let mut plan = RemovalPlan::default();
    let mut entry_index = 0;
    for row in rows {
        let chosen = keys.contains(&row.row_key);
        if let Some(entry_id) = &row.entry_id {
            if chosen {
                plan.entries.push(EntryRemoval {
                    entry_id: entry_id.clone(),
                    item_id: text(&row.track["jellyfinId"]),
                    position: entry_index,
                    track: row.track.clone(),
                });
            }
            entry_index += 1;
        } else if let Some(wait) = row.pending.as_ref().filter(|_| chosen) {
            let item = pending.iter().find(|item| item.operation_id == wait.operation_id);
            plan.waits.push(WaitRemoval {
                operation_id: wait.operation_id.clone(),
                external_id: item
                    .and_then(|item| item.external_id.clone())
                    .or_else(|| text(&row.track["external"]["id"])),
                position: item.and_then(|item| item.position),
                duplicate: item.and_then(|item| item.duplicate) == Some(true),
                track: row.track.clone(),
            });
        }
    }
    plan
}

/// `restoreOrder` : les entrées à remettre, dans l'ordre qui rend à chacune sa place.
pub fn restore_order(entries: &[EntryRemoval]) -> Vec<EntryRemoval> {
    let mut out: Vec<EntryRemoval> = entries
        .iter()
        .filter(|entry| entry.item_id.is_some())
        .cloned()
        .collect();
    out.sort_by_key(|entry| entry.position);
    out
}
