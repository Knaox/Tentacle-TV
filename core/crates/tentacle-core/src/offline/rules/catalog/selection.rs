//! Logique du mode sélection des titres gardés.
//!
//! Portage à l'identique de `catalog/selection.ts` (offline-core). Elle porte
//! les seuls invariants qui peuvent mordre : une sélection qui garde des
//! identifiants disparus, et un « tout sélectionner » qui ne dit pas la même
//! chose que la case à cocher d'en-tête. Les deux se produisent pour de vrai :
//! la liste se rafraîchit toute seule, et un transfert qui se termine peut
//! faire disparaître une ligne cochée sous les doigts de l'utilisateur.
//!
//! Une sélection (`Set<number>`) est ici une liste SANS DOUBLON, dans l'ordre
//! d'insertion.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_math::js_same_value_zero;

/// Ce qu'une sélection peut valoir vis-à-vis de la liste affichée.
/// ⚠️ Ces valeurs traversent : elles ne se traduisent pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineSelectionState {
    Aucune,
    Partielle,
    Totale,
}

fn has(set: &[f64], id: f64) -> bool {
    set.iter().any(|known| js_same_value_zero(*known, id))
}

/// `new Set(values)` : sans doublon, dans l'ordre.
fn unique(values: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    for value in values {
        if !has(&out, *value) {
            out.push(*value);
        }
    }
    out
}

/// Retire de la sélection ce qui n'est plus dans la liste. Sans ce nettoyage,
/// le compteur annoncerait « 5 éléments » là où trois seulement partiraient.
pub fn prune_selection(selection: &[f64], present: &[f64]) -> Vec<f64> {
    selection.iter().copied().filter(|id| has(present, *id)).collect()
}

pub fn toggle_selection(selection: &[f64], id: f64) -> Vec<f64> {
    if has(selection, id) {
        return selection
            .iter()
            .copied()
            .filter(|known| !js_same_value_zero(*known, id))
            .collect();
    }
    let mut out = selection.to_vec();
    out.push(id);
    out
}

/// État de la sélection face à la liste. Une liste VIDE vaut `aucune` et
/// jamais `totale` : la case d'en-tête apparaîtrait cochée sans qu'aucun
/// élément ne le soit.
pub fn selection_state(selection: &[f64], present: &[f64]) -> OfflineSelectionState {
    if present.is_empty() || selection.is_empty() {
        return OfflineSelectionState::Aucune;
    }
    let kept = present.iter().filter(|id| has(selection, **id)).count();
    if kept == 0 {
        OfflineSelectionState::Aucune
    } else if kept == present.len() {
        OfflineSelectionState::Totale
    } else {
        OfflineSelectionState::Partielle
    }
}

/// Bascule « tout sélectionner » : tout sauf totale → on prend tout ; totale →
/// on vide. Une sélection PARTIELLE se complète donc au lieu de se vider.
pub fn toggle_all_selection(selection: &[f64], present: &[f64]) -> Vec<f64> {
    if selection_state(selection, present) == OfflineSelectionState::Totale {
        Vec::new()
    } else {
        unique(present)
    }
}
