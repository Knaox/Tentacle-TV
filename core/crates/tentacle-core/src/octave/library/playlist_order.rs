//! L'ordre d'une playlist Jellyfin, réécrit par la FIN —
//! `apps/backend/src/music/playlists/playlistOrder.ts`. Pur.
//!
//! Relevés du banc du serveur (Jellyfin 10.11) : `POST /Playlists/{id}/Items`
//! n'ajoute qu'à la FIN ; un élément déjà présent n'est jamais ajouté deux
//! fois. Insérer à `position` ou déplacer, c'est donc : connaître l'ordre
//! VOULU, puis retirer les entrées à partir du premier rang qui diffère et
//! remettre la fin voulue. La tête ne bouge jamais.

use crate::octave::lists::list_order::{ListOrderSubject, MusicCustomEntry, MusicListNewcomers, apply_custom_order};

/// Une entrée d'une playlist : son identifiant d'entrée, et l'élément qu'elle porte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistEntryRef {
    pub entry_id: String,
    pub item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TailRewrite {
    /// Les entrées à retirer, du premier rang qui diffère à la fin.
    pub remove: Vec<String>,
    /// Les éléments à rajouter, dans l'ordre, après la tête gardée.
    pub append: Vec<String>,
}

fn unique(ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out
}

/// L'ordre voulu après l'insertion de `item_ids` à `position` (0 = tête ;
/// absente ou au-delà = fin).
pub fn inserted_order(current: &[PlaylistEntryRef], item_ids: &[String], position: Option<f64>) -> Vec<String> {
    let at = match position {
        Some(position) if !position.is_nan() => (position.floor().max(0.0) as usize).min(current.len()),
        Some(_) => 0,
        None => current.len(),
    };
    let inserted = unique(item_ids);
    // Un titre inséré qui était déjà là change de place : il n'y est qu'une fois.
    let kept = |entries: &[PlaylistEntryRef]| -> Vec<String> {
        entries
            .iter()
            .map(|entry| entry.item_id.clone())
            .filter(|id| !inserted.contains(id))
            .collect()
    };
    let mut out = kept(&current[..at]);
    out.extend(inserted.iter().cloned());
    out.extend(kept(&current[at..]));
    out
}

/// L'ordre voulu après le déplacement de `entry_id` au rang `new_index` ;
/// `None` si l'entrée n'existe pas.
pub fn moved_order(current: &[PlaylistEntryRef], entry_id: &str, new_index: f64) -> Option<Vec<String>> {
    let from = current.iter().position(|entry| entry.entry_id == entry_id)?;
    let mut ids: Vec<String> = current.iter().map(|entry| entry.item_id.clone()).collect();
    let moved = ids.remove(from);
    let at = if new_index.is_nan() {
        0
    } else {
        (new_index.floor().max(0.0) as usize).min(ids.len())
    };
    ids.insert(at, moved);
    Some(ids)
}

/// L'ordre voulu quand le client envoie l'ordre COMPLET de ses entrées (un
/// glisser). Une entrée qu'il ne connaissait pas reste juste après son
/// prédécesseur ; une entrée qu'il cite et qui n'existe plus est ignorée.
pub fn reordered_order(current: &[PlaylistEntryRef], entry_ids: &[String]) -> Vec<String> {
    let subjects: Vec<ListOrderSubject> = current
        .iter()
        .map(|entry| ListOrderSubject {
            key: entry.entry_id.clone(),
            recording: None,
        })
        .collect();
    let custom: Vec<MusicCustomEntry> = entry_ids
        .iter()
        .map(|k| MusicCustomEntry { k: k.clone(), r: None })
        .collect();
    apply_custom_order(&subjects, Some(&custom), MusicListNewcomers::After)
        .into_iter()
        .map(|index| current[index].item_id.clone())
        .collect()
}

/// L'ordre voulu, sans rien PERDRE de `entries` — `keepingAll` du serveur (vague 4M, M-19 : un titre ajouté à la main
/// ne disparaît jamais) : un élément de la playlist que `desired` ignore — posé hors de cette écriture (le serveur et
/// son extension, un autre client de Jellyfin) entre deux lectures — est gardé à la fin, dans l'ordre de la playlist.
/// Aucun geste ne retire un titre par une réécriture (le retrait passe par l'entrée).
pub fn keeping_all(entries: &[PlaylistEntryRef], desired: &[String]) -> Vec<String> {
    let mut out = desired.to_vec();
    for entry in entries {
        if !out.contains(&entry.item_id) {
            out.push(entry.item_id.clone());
        }
    }
    out
}

/// Ce qu'il faut retirer et rajouter pour passer de `current` à `desired` ;
/// `None` s'ils sont égaux.
pub fn plan_rewrite(current: &[PlaylistEntryRef], desired: &[String]) -> Option<TailRewrite> {
    let start = current
        .iter()
        .zip(desired)
        .take_while(|(entry, wanted)| entry.item_id == **wanted)
        .count();
    if start == current.len() && start == desired.len() {
        return None;
    }
    Some(TailRewrite {
        remove: current[start..].iter().map(|entry| entry.entry_id.clone()).collect(),
        append: desired[start..].to_vec(),
    })
}
