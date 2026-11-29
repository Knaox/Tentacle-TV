//! LA SÉLECTION de titres à supprimer — portage à l'identique de
//! `packages/shared/src/libraryDelete/deletionSelection.ts`.
//!
//! Portée par des IDENTIFIANTS, jamais par des index ni des cellules : elle
//! survit au démontage des cartes hors écran et au chargement des pages
//! suivantes. Un titre ne se coche que si Jellyfin a dit que CE compte peut le
//! supprimer (`CanDelete`) : inconnu (pas encore relevé) = pas cochable.
//!
//! Le cœur garde LA sélection en cours (une seule à la fois : un mode de
//! suppression à l'écran) avec le relevé qui dit ce qui se coche ; l'écran
//! envoie ses gestes et dessine ce qu'on lui rend.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::index::DeletableIndex;

/// La sélection : les titres cochés, dans l'ordre où ils l'ont été, et
/// l'origine d'une plage (Maj + clic).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DeletionSelection")]
pub struct Selection {
    pub selected: Vec<String>,
    pub anchor: Option<String>,
}

impl Selection {
    fn has(&self, id: &str) -> bool {
        self.selected.iter().any(|known| known == id)
    }
}

/// Un `Set` de JavaScript : l'ordre d'insertion, l'appartenance en temps constant.
struct OrderedSet {
    order: Vec<String>,
    members: HashSet<String>,
}

impl OrderedSet {
    fn of(ids: &[String]) -> Self {
        let mut set = Self {
            order: Vec::with_capacity(ids.len()),
            members: HashSet::with_capacity(ids.len()),
        };
        for id in ids {
            set.add(id);
        }
        set
    }

    fn add(&mut self, id: &str) {
        if self.members.insert(id.to_owned()) {
            self.order.push(id.to_owned());
        }
    }

    fn remove(&mut self, id: &str) {
        if self.members.remove(id) {
            self.order.retain(|known| known != id);
        }
    }

    fn into_vec(self) -> Vec<String> {
        self.order
    }
}

/// Un geste sur la sélection.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "DeletionGesture")]
pub enum Gesture {
    /// Coche ou décoche un titre ; un titre non supprimable ne bouge pas.
    Toggle { id: String },
    /// Maj + clic : la plage de l'origine au titre visé, dans l'ordre affiché.
    Range { id: String },
    /// Tout sélectionner : chaque titre supprimable du relevé (toute la bibliothèque filtrée).
    All,
    /// Tout décocher.
    Clear,
    /// Ne garde que les titres encore présents (filtre changé, titre parti).
    Prune { present: Vec<String> },
}

pub fn toggle(state: &Selection, id: &str, selectable: impl Fn(&str) -> bool) -> Selection {
    if !selectable(id) {
        return state.clone();
    }
    let mut selected = OrderedSet::of(&state.selected);
    if state.has(id) {
        selected.remove(id);
    } else {
        selected.add(id);
    }
    Selection {
        selected: selected.into_vec(),
        anchor: Some(id.to_owned()),
    }
}

/// La plage prend l'état du titre visé APRÈS le geste (coché si on coche,
/// décoché si on décoche — comme le Finder). Sans origine connue dans
/// l'ordre : un simple basculement. Les titres non supprimables de la plage
/// sont sautés ; l'origine reste.
pub fn range(state: &Selection, id: &str, order: &[&str], selectable: impl Fn(&str) -> bool) -> Selection {
    let from = state
        .anchor
        .as_deref()
        .and_then(|anchor| order.iter().position(|known| *known == anchor));
    let to = order.iter().position(|known| *known == id);
    let (Some(from), Some(to)) = (from, to) else {
        return toggle(state, id, selectable);
    };
    let check = !state.has(id);
    let mut selected = OrderedSet::of(&state.selected);
    let (start, end) = if from <= to { (from, to) } else { (to, from) };
    for current in &order[start..=end] {
        if !selectable(current) {
            continue;
        }
        if check {
            selected.add(current);
        } else {
            selected.remove(current);
        }
    }
    Selection {
        selected: selected.into_vec(),
        anchor: state.anchor.clone(),
    }
}

pub fn select_all(order: &[&str], selectable: impl Fn(&str) -> bool) -> Selection {
    let mut selected = OrderedSet::of(&[]);
    for id in order.iter().filter(|id| selectable(id)) {
        selected.add(id);
    }
    Selection {
        selected: selected.into_vec(),
        anchor: None,
    }
}

pub fn prune(state: &Selection, present: &[String], selectable: impl Fn(&str) -> bool) -> Selection {
    let present: HashSet<&str> = present.iter().map(String::as_str).collect();
    let kept: Vec<String> = state
        .selected
        .iter()
        .filter(|id| present.contains(id.as_str()) && selectable(id))
        .cloned()
        .collect();
    if kept.len() == state.selected.len() {
        return state.clone();
    }
    let anchor = state.anchor.clone().filter(|anchor| kept.contains(anchor));
    Selection { selected: kept, anchor }
}

/// Le geste appliqué, d'après le relevé en cours.
pub fn apply(state: &Selection, gesture: &Gesture, index: &DeletableIndex) -> Selection {
    let deletable: HashSet<&str> = index
        .entries
        .iter()
        .filter(|entry| entry.can_delete)
        .map(|entry| entry.id.as_str())
        .collect();
    let selectable = |id: &str| deletable.contains(id);
    match gesture {
        Gesture::Toggle { id } => toggle(state, id, selectable),
        Gesture::Range { id } => range(state, id, &index.order(), selectable),
        Gesture::All => select_all(&index.order(), selectable),
        Gesture::Clear => Selection::default(),
        Gesture::Prune { present } => prune(state, present, selectable),
    }
}

/// Les noms à montrer dans la confirmation : les premiers, puis « et N autres ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DeletionPreview")]
pub struct Preview {
    pub names: Vec<String>,
    pub more: usize,
}

pub fn confirmation_preview(names: &[String], shown: usize) -> Preview {
    // Six noms valent mieux que cinq et « et 1 autre ».
    let count = if names.len() <= shown + 1 { names.len() } else { shown };
    Preview {
        names: names[..count].to_vec(),
        more: names.len() - count,
    }
}
