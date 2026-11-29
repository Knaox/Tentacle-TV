//! Les ARRIVÉES dans une rangée de cartes : la clé d'une carte, et ce qui a
//! bougé d'une version de la rangée à la suivante. Portage à l'identique de
//! `packages/shared/src/utils/rowArrivals.ts`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La clé d'une carte est l'identifiant de son TITRE, jamais sa position. Un
/// titre présent deux fois reçoit `id~2`, `id~3`… : clés uniques et stables.
pub fn row_item_keys<S: AsRef<str>>(ids: &[S]) -> Vec<String> {
    let mut seen: HashMap<&str, u32> = HashMap::new();
    ids.iter()
        .map(|id| {
            let id = id.as_ref();
            let count = seen.entry(id).or_insert(0);
            *count += 1;
            if *count == 1 {
                id.to_owned()
            } else {
                format!("{id}~{count}")
            }
        })
        .collect()
}

/// Une carte restée, déplacée : sa clé, et son ancienne position − la nouvelle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RowMove {
    pub key: String,
    pub by: i32,
}

/// Ce qui a bougé d'une version de la rangée à la suivante, dans l'ordre de
/// la nouvelle version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RowShift {
    /// Les cartes qui n'étaient pas là.
    pub arrived: Vec<String>,
    /// Les cartes restées, déplacées.
    pub moved: Vec<RowMove>,
}

/// Compare deux versions des clés d'une rangée. Rien sans version précédente,
/// ni depuis une rangée vide : sa première apparition n'est pas une arrivée.
pub fn row_shift<S: AsRef<str>>(previous: Option<&[S]>, next: &[S]) -> RowShift {
    let Some(previous) = previous.filter(|keys| !keys.is_empty()) else {
        return RowShift::default();
    };
    // Une clé en double garde sa DERNIÈRE position, comme `new Map(entries)`.
    let before: HashMap<&str, usize> = previous
        .iter()
        .enumerate()
        .map(|(index, key)| (key.as_ref(), index))
        .collect();
    let mut shift = RowShift::default();
    for (index, key) in next.iter().enumerate() {
        let key = key.as_ref();
        match before.get(key) {
            // Un `Set` : une clé en double n'arrive qu'une fois.
            None if !shift.arrived.iter().any(|known| known == key) => shift.arrived.push(key.to_owned()),
            None => {}
            Some(old) if *old != index => set_move(&mut shift.moved, key, *old as i32 - index as i32),
            Some(_) => {}
        }
    }
    shift
}

/// `Map.set` : une clé déjà là garde sa place et prend la nouvelle valeur.
fn set_move(moved: &mut Vec<RowMove>, key: &str, by: i32) {
    match moved.iter_mut().find(|entry| entry.key == key) {
        Some(entry) => entry.by = by,
        None => moved.push(RowMove {
            key: key.to_owned(),
            by,
        }),
    }
}
