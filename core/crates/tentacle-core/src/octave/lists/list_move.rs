//! Le GLISSER d'une liste de titres — le port de `listView.ts` (`movedRows`,
//! `customOf`, `jellyfinOrderOf`, `prefsAfterMove`) et du glisser d'une
//! PARTIE de `useListOrder.ts` (`movedAmong`) :
//!
//! - le glisser part TOUJOURS de l'ordre affiché, et le tri passe à
//!   « Personnalisé » (l'ordre affiché, ce titre déplacé) ;
//! - une attente garde son identité dans l'ordre (sa place survit à son
//!   entrée dans la bibliothèque) ;
//! - l'écran ne montre qu'une partie (« Sur cet appareil ») : le titre se
//!   déplace parmi TOUS, les titres cachés gardent leur place ;
//! - une playlist Jellyfin reçoit aussi le nouvel ordre de SES entrées, avec
//!   l'ordre d'avant (la file d'envoi lit contre lui ce qui a bougé).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::list_order::{ListOrderSubject, MusicListPrefs, custom_entries_of};
use super::list_sort::list_alias;
use super::order_merge::{OrderMembership, merge_order};

/// Une rangée, telle que le glisser la lit.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct ListMoveRow {
    /// La clé de la RANGÉE (une attente a la sienne).
    pub row_key: String,
    /// La clé du TITRE (celle de l'ordre personnalisé).
    pub key: String,
    pub title: String,
    /// Son premier artiste.
    pub artist: String,
    /// Son MBID d'enregistrement : le cœur en tire l'identité (`listAlias`).
    pub recording: Option<String>,
    pub pending: bool,
    /// Son entrée dans la playlist Jellyfin, s'il y en a une.
    pub entry_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ListMoveAsk {
    /// Les rangées MONTRÉES, dans l'ordre affiché.
    pub shown: Vec<ListMoveRow>,
    /// La liste COMPLÈTE dans son ordre affiché, quand l'écran n'en montre qu'une partie.
    #[serde(default)]
    #[ts(optional)]
    pub full: Option<Vec<ListMoveRow>>,
    /// L'ordre NATUREL de la source (de la liste complète s'il y en a une) : celui de la playlist Jellyfin.
    pub natural: Vec<ListMoveRow>,
    /// Les rangs de départ et d'arrivée, dans la liste affichée.
    pub from: usize,
    pub to: usize,
    pub prefs: MusicListPrefs,
}

/// Ce que devient l'ordre de la playlist JELLYFIN après un glisser.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ListJellyfinOrder {
    pub entry_ids: Vec<String>,
    pub keys: Vec<String>,
    /// L'ordre de ses titres AVANT le glisser.
    pub base: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListMoveTold {
    /// La préférence à garder : « Personnalisé », dans l'ordre glissé.
    pub prefs: MusicListPrefs,
    /// Les clés de titre MONTRÉES avant le glisser (la base de la file d'envoi).
    pub base: Vec<String>,
    /// Le nouvel ordre des entrées Jellyfin (vide : rien à réécrire chez lui).
    pub jellyfin: ListJellyfinOrder,
}

/// L'ordre après avoir glissé la rangée `from` à la place `to`.
fn moved_rows(rows: &[ListMoveRow], from: usize, to: usize) -> Vec<ListMoveRow> {
    let mut next = rows.to_vec();
    if from == to || from >= rows.len() {
        return next;
    }
    let moved = next.remove(from);
    next.insert(to.min(next.len()), moved);
    next
}

/// Le glisser d'une partie appliqué à la liste entière : les rangées cachées restent à leur place.
fn moved_among(all: &[ListMoveRow], shown: &[ListMoveRow], moved: &[ListMoveRow]) -> Vec<ListMoveRow> {
    let keys_of = |rows: &[ListMoveRow]| rows.iter().map(|row| row.row_key.clone()).collect::<Vec<_>>();
    let keys = merge_order(&keys_of(shown), &keys_of(moved), &keys_of(all), OrderMembership::Union);
    let find = |rows: &[ListMoveRow], key: &str| rows.iter().find(|row| row.row_key == key).cloned();
    keys.iter()
        .filter_map(|key| find(shown, key).or_else(|| find(all, key)))
        .collect()
}

pub fn list_move(ask: &ListMoveAsk) -> ListMoveTold {
    let before: &[ListMoveRow] = ask.full.as_deref().unwrap_or(&ask.shown);
    let in_shown = moved_rows(&ask.shown, ask.from, ask.to);
    let moved = match &ask.full {
        Some(_) => moved_among(before, &ask.shown, &in_shown),
        None => in_shown,
    };
    let subjects: Vec<ListOrderSubject> = moved
        .iter()
        .map(|row| ListOrderSubject {
            key: row.key.clone(),
            recording: list_alias(row.recording.as_deref(), &row.title, &row.artist),
        })
        .collect();
    let pending: Vec<bool> = moved
        .iter()
        .map(|row| moved.iter().any(|other| other.pending && other.key == row.key))
        .collect();
    let entries: Vec<&ListMoveRow> = moved.iter().filter(|row| row.entry_id.is_some()).collect();
    ListMoveTold {
        prefs: MusicListPrefs {
            sort: "custom".to_owned(),
            direction: ask.prefs.direction.clone(),
            custom: Some(custom_entries_of(&subjects, &pending)),
        },
        base: before.iter().map(|row| row.key.clone()).collect(),
        jellyfin: ListJellyfinOrder {
            entry_ids: entries.iter().filter_map(|row| row.entry_id.clone()).collect(),
            keys: entries.iter().map(|row| row.key.clone()).collect(),
            base: ask
                .natural
                .iter()
                .filter(|row| row.entry_id.is_some())
                .map(|row| row.key.clone())
                .collect(),
        },
    }
}
