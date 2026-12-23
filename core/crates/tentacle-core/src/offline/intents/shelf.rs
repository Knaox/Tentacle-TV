//! Sur la porte : les règles de l'ÉCRAN des titres gardés — la sélection multiple, l'ordre et les
//! noms des lignes, le bouton « Garder hors ligne », ce que « Retirer de cet appareil » retire.
//! Un écran entier en une demande : la liste du moteur (`offline.list`) y revient telle quelle.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::rules::catalog::{
    self, DeviceItemState, KeepButtonLook, KeptLine, OfflineSelectionState, RemovalTarget,
};

/// Un geste sur la sélection des titres gardés.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineSelectionGesture {
    /// La liste a changé : ce qui n'y est plus quitte la sélection.
    Prune,
    /// Une ligne cochée ou décochée.
    Toggle { id: f64 },
    /// La case d'en-tête : tout prendre, ou tout vider si tout l'était.
    ToggleAll,
}

/// La sélection après le geste, et ce que dit la case d'en-tête.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineSelectionView {
    pub selection: Vec<f64>,
    pub state: OfflineSelectionState,
}

/// Une ligne de la page, dans son ordre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeptRow {
    pub file_id: i64,
    /// Son nom dans la section de sa série, qui ne se répète pas.
    pub in_series: KeptLine,
    /// Son nom hors de toute section : la série devant.
    pub alone: KeptLine,
}

/// La page des titres gardés : les lignes dans l'ordre, et les séries, chacune une fois.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeptRows {
    pub rows: Vec<OfflineKeptRow>,
    pub series: Vec<String>,
}

/// Un titre dont on montre le bouton « Garder ».
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeepButtonAsk {
    /// Ce que l'appareil en garde ; `null` : rien.
    pub state: Option<DeviceItemState>,
    /// Un épisode (son libellé diffère de celui d'un film).
    #[serde(default)]
    pub episode: bool,
}

/// Le bouton d'un titre : son aspect, et s'il garde encore quelque chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeepButton {
    #[serde(flatten)]
    #[ts(flatten)]
    pub look: KeepButtonLook,
    /// Faux : le titre est déjà pris en charge, le bouton mène aux transferts.
    pub offered: bool,
}

/// Ce que retire « Retirer de cet appareil ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineRemovalPlan {
    /// Le geste s'offre-t-il ? Une copie complète au moins.
    pub offered: bool,
    /// Les fichiers à retirer, chacun une fois.
    pub files: Vec<i64>,
    /// Combien de titres : la confirmation le dit.
    pub titles: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum OfflineShelfIntent {
    /// La sélection multiple ; sans `gesture`, l'état de la case d'en-tête seul.
    KeptSelection {
        selection: Vec<f64>,
        present: Vec<f64>,
        #[serde(default)]
        #[ts(optional = nullable)]
        gesture: Option<OfflineSelectionGesture>,
    },
    KeptRows {
        entries: Vec<OfflineListEntry>,
    },
    KeepButtons {
        items: Vec<OfflineKeepButtonAsk>,
    },
    RemovalPlan {
        entries: Vec<OfflineListEntry>,
        target: RemovalTarget,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineShelfAnswer {
    KeptSelection(OfflineSelectionView),
    KeptRows(OfflineKeptRows),
    KeepButtons(Vec<OfflineKeepButton>),
    RemovalPlan(OfflineRemovalPlan),
}

pub fn handle(intent: OfflineShelfIntent) -> OfflineShelfAnswer {
    use OfflineShelfAnswer as A;
    use OfflineShelfIntent as I;
    match intent {
        I::KeptSelection {
            selection,
            present,
            gesture,
        } => {
            let selection = match gesture {
                None => selection,
                Some(OfflineSelectionGesture::Prune) => catalog::prune_selection(&selection, &present),
                Some(OfflineSelectionGesture::Toggle { id }) => catalog::toggle_selection(&selection, id),
                Some(OfflineSelectionGesture::ToggleAll) => catalog::toggle_all_selection(&selection, &present),
            };
            A::KeptSelection(OfflineSelectionView {
                state: catalog::selection_state(&selection, &present),
                selection,
            })
        }
        I::KeptRows { mut entries } => {
            entries.sort_by(catalog::kept_order);
            A::KeptRows(OfflineKeptRows {
                series: catalog::kept_series(&entries.iter().collect::<Vec<_>>()),
                rows: entries
                    .iter()
                    .map(|entry| OfflineKeptRow {
                        file_id: entry.file.id,
                        in_series: catalog::kept_line(entry, true),
                        alone: catalog::kept_line(entry, false),
                    })
                    .collect(),
            })
        }
        I::KeepButtons { items } => A::KeepButtons(
            items
                .iter()
                .map(|item| OfflineKeepButton {
                    look: catalog::keep_button_look(item.state, item.episode),
                    offered: catalog::keep_offered(item.state),
                })
                .collect(),
        ),
        I::RemovalPlan { entries, target } => A::RemovalPlan(OfflineRemovalPlan {
            offered: catalog::removal_offered(&entries, &target),
            files: catalog::files_to_remove(&entries, &target),
            titles: catalog::removal_count(&entries, &target),
        }),
    }
}
