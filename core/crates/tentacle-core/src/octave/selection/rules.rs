//! La sélection multiple de titres (retour de Damien du 25/10), règle pure — `selection/selectionRules.ts` :
//! - Cmd-clic (Ctrl-clic hors Mac) ajoute ou retire UN titre ; Maj-clic étend du dernier titre désigné (l'ancre)
//!   au titre cliqué, sans rien perdre de ce qui était déjà choisi ;
//! - la case à cocher d'une rangée fait de même (Maj compris) ;
//! - dès qu'un titre est choisi, la liste est « en sélection » : un clic simple coche ou décoche, il ne lit plus —
//!   Échap ou « × » en sortent ;
//! - une seule liste à la fois : choisir dans une autre liste repart de zéro ;
//! - « Sélectionner » OUVRE la sélection sans rien choisir (`open`) : décocher le dernier titre la garde ouverte.
//!
//! Les clés choisies forment un ENSEMBLE gardé dans l'ordre où elles sont entrées (le `Set` du TypeScript).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'état d'une sélection (`SelectionState`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionState")]
pub struct SelectionState {
    /// La liste qui tient la sélection ; `null` : aucune.
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub keys: Vec<String>,
    /// Le dernier titre désigné (point de départ d'un Maj-clic).
    #[serde(default)]
    pub anchor: Option<String>,
    /// Ouverte par « Sélectionner » : elle reste ouverte sans aucun titre choisi.
    #[serde(default)]
    pub open: bool,
}

/// Les touches tenues pendant un clic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveClickModifiers")]
pub struct ClickModifiers {
    #[serde(default)]
    pub meta_key: bool,
    #[serde(default)]
    pub ctrl_key: bool,
    #[serde(default)]
    pub shift_key: bool,
}

fn with(keys: &mut Vec<String>, key: &str) {
    if !keys.iter().any(|known| known == key) {
        keys.push(key.to_owned());
    }
}

/// Ce que fait un clic sur une rangée : « toggle », « range », ou « play » (lire).
pub fn click_gesture(modifiers: ClickModifiers, selecting: bool) -> &'static str {
    if modifiers.shift_key {
        "range"
    } else if modifiers.meta_key || modifiers.ctrl_key || selecting {
        "toggle"
    } else {
        "play"
    }
}

/// Un geste (« toggle » ou « range ») sur `key` dans la liste `owner` (ses clés dans l'ordre affiché).
pub fn apply_gesture(
    state: &SelectionState,
    owner: &str,
    order: &[String],
    key: &str,
    gesture: &str,
) -> SelectionState {
    let own = state.owner.as_deref() == Some(owner);
    let mut keys = if own { state.keys.clone() } else { Vec::new() };
    let open = own && state.open;
    let anchor = state.anchor.clone().filter(|anchor| own && order.contains(anchor));
    if gesture == "range"
        && let Some(anchor) = anchor
    {
        let from = order.iter().position(|known| *known == anchor).unwrap_or(0);
        let Some(to) = order.iter().position(|known| known == key) else {
            return state.clone();
        };
        for known in &order[from.min(to)..=from.max(to)] {
            with(&mut keys, known);
        }
        return SelectionState {
            owner: Some(owner.to_owned()),
            keys,
            anchor: Some(anchor),
            open,
        };
    }
    // Un Maj-clic sans ancre désigne simplement ce titre.
    if gesture == "toggle" && keys.iter().any(|known| known == key) {
        keys.retain(|known| known != key);
    } else {
        with(&mut keys, key);
    }
    if keys.is_empty() {
        return if open {
            open_selection(owner)
        } else {
            SelectionState::default()
        };
    }
    SelectionState {
        owner: Some(owner.to_owned()),
        keys,
        anchor: Some(key.to_owned()),
        open,
    }
}

/// « Sélectionner » : la sélection de cette liste s'ouvre, vide.
pub fn open_selection(owner: &str) -> SelectionState {
    SelectionState {
        owner: Some(owner.to_owned()),
        keys: Vec::new(),
        anchor: None,
        open: true,
    }
}

/// La liste est-elle en sélection (un titre choisi, ou ouverte par « Sélectionner ») ?
pub fn is_selecting(state: &SelectionState, owner: &str) -> bool {
    state.owner.as_deref() == Some(owner) && (!state.keys.is_empty() || state.open)
}

/// Tout choisir (Cmd-A).
pub fn select_all(owner: &str, order: &[String], open: bool) -> SelectionState {
    if order.is_empty() {
        return if open {
            open_selection(owner)
        } else {
            SelectionState::default()
        };
    }
    let mut keys = Vec::new();
    for key in order {
        with(&mut keys, key);
    }
    SelectionState {
        owner: Some(owner.to_owned()),
        keys,
        anchor: order.first().cloned(),
        open,
    }
}

/// La liste a changé (un titre retiré, une page de plus) : ce qui n'y est plus quitte la sélection.
pub fn prune_selection(state: &SelectionState, owner: &str, order: &[String]) -> SelectionState {
    if state.owner.as_deref() != Some(owner) {
        return state.clone();
    }
    let keys: Vec<String> = state.keys.iter().filter(|key| order.contains(key)).cloned().collect();
    if keys.len() == state.keys.len() {
        return state.clone();
    }
    if keys.is_empty() {
        return if state.open {
            open_selection(owner)
        } else {
            SelectionState::default()
        };
    }
    SelectionState {
        owner: Some(owner.to_owned()),
        keys,
        anchor: state.anchor.clone().filter(|anchor| order.contains(anchor)),
        open: state.open,
    }
}

/// Les clés choisies, dans l'ordre de la liste (les gestes groupés gardent l'ordre affiché).
pub fn ordered_keys(order: &[String], keys: &[String]) -> Vec<String> {
    order.iter().filter(|key| keys.contains(key)).cloned().collect()
}
