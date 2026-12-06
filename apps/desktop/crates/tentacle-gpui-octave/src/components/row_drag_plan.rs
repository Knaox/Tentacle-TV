//! Ce qu'écrit un titre glissé dans une playlist — `useListOrder.ts` (`onMove` : `prefsAfterMove`,
//! `jellyfinOrderOf`) et `enrichRows.ts` (`entryMove`) : les rangées AFFICHÉES ne sont pas toutes des entrées de la
//! playlist Jellyfin, et aucune ne coupe plus le glisser de toute la liste (retour de Damien du 06/12, « je ne peux
//! toujours pas glisser ») :
//!
//! - une suggestion d'Enrichir (`suggestion:<id>`) n'est pas dans la playlist : elle ne se glisse pas, et les titres
//!   se déplacent parmi les ENTRÉES seulement (elle reste à sa place stable) ;
//! - un titre en attente de l'extension (`pending:<id>`) se déplace dans l'ordre du COMPTE, et n'entre pas dans
//!   l'ordre écrit chez Jellyfin, qui ne le connaît pas encore ;
//! - une playlist partagée ou qu'on ne peut pas modifier garde l'ordre de Jellyfin : seul l'ordre du compte change.

use crate::data::{enrich, playlist_pending};

/// L'ordre des entrées de la playlist Jellyfin après le glisser : entrées, clés de titre, et clés d'avant.
#[derive(Debug, PartialEq, Eq)]
pub struct JellyfinOrder {
    pub entry_ids: Vec<String>,
    pub keys: Vec<String>,
    pub base: Vec<String>,
}

/// Ce que le glisser écrit : l'ordre personnalisé du compte (et la liste d'avant), et celui de Jellyfin s'il change.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub custom: Vec<String>,
    pub base: Vec<String>,
    pub jellyfin: Option<JellyfinOrder>,
}

/// `entryMove` : la rangée affichée `from` lâchée sur `to`, en rangs parmi les seules entrées (les suggestions ôtées).
/// Rien si la rangée prise est une suggestion, ou si l'entrée ne change pas de rang parmi les entrées.
pub fn entry_move(suggestion: &[bool], from: usize, to: usize) -> Option<(usize, usize)> {
    if from == to || from >= suggestion.len() || to >= suggestion.len() || suggestion[from] {
        return None;
    }
    let mut order: Vec<usize> = (0..suggestion.len()).collect();
    let moved = order.remove(from);
    order.insert(to, moved);
    let entry_from = suggestion[..from].iter().filter(|shown| !**shown).count();
    let entry_to = order
        .iter()
        .filter(|index| !suggestion[**index])
        .position(|index| *index == moved)?;
    (entry_from != entry_to).then_some((entry_from, entry_to))
}

fn moved<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut next = items.to_vec();
    let item = next.remove(from);
    next.insert(to, item);
    next
}

/// Le plan d'un glisser de la rangée affichée `from` sur `to`. `entries` et `keys` : les rangées affichées, au même
/// rang ; `writes_jellyfin` : une playlist à soi, modifiable, non partagée.
pub fn plan(entries: &[String], keys: &[String], writes_jellyfin: bool, from: usize, to: usize) -> Option<Plan> {
    let suggestion: Vec<bool> = entries.iter().map(|entry| enrich::is_row(entry)).collect();
    let (from, to) = entry_move(&suggestion, from, to)?;
    let rows: Vec<(String, String)> = entries
        .iter()
        .zip(keys)
        .filter(|(entry, _)| !enrich::is_row(entry))
        .map(|(entry, key)| (entry.clone(), key.clone()))
        .collect();
    let after = moved(&rows, from, to);
    let in_jellyfin = |rows: &[(String, String)]| -> Vec<(String, String)> {
        rows.iter()
            .filter(|(entry, _)| !playlist_pending::is_pending(entry))
            .cloned()
            .collect()
    };
    let (real_before, real_after) = (in_jellyfin(&rows), in_jellyfin(&after));
    let jellyfin = (writes_jellyfin && real_before != real_after).then(|| JellyfinOrder {
        entry_ids: real_after.iter().map(|(entry, _)| entry.clone()).collect(),
        keys: real_after.iter().map(|(_, key)| key.clone()).collect(),
        base: real_before.iter().map(|(_, key)| key.clone()).collect(),
    });
    Some(Plan {
        custom: after.into_iter().map(|(_, key)| key).collect(),
        base: rows.into_iter().map(|(_, key)| key).collect(),
        jellyfin,
    })
}

#[cfg(test)]
mod tests {
    use super::{entry_move, plan};

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn une_suggestion_ne_se_glisse_pas_et_les_titres_bougent_autour_d_elle() {
        // a, [s], b, c : « c » lâché sur la suggestion passe avant « b ».
        let shown = [false, true, false, false];
        assert_eq!(entry_move(&shown, 3, 1), Some((2, 1)));
        assert_eq!(entry_move(&shown, 1, 3), None);
        // « a » lâché sur la suggestion qui le suit : il reste premier des entrées.
        assert_eq!(entry_move(&shown, 0, 1), None);
        assert_eq!(entry_move(&shown, 0, 3), Some((0, 2)));
    }

    #[test]
    fn enrichir_intercale_ne_coupe_plus_le_glisser() {
        let entries = strings(&["e1", "suggestion:s", "e2", "e3"]);
        let keys = strings(&["a", "s", "b", "c"]);
        let told = plan(&entries, &keys, true, 3, 0).expect("le titre se déplace");
        assert_eq!(told.custom, strings(&["c", "a", "b"]));
        assert_eq!(told.base, strings(&["a", "b", "c"]));
        let jellyfin = told.jellyfin.expect("l'ordre de Jellyfin change");
        assert_eq!(jellyfin.entry_ids, strings(&["e3", "e1", "e2"]));
        assert_eq!(jellyfin.base, strings(&["a", "b", "c"]));
    }

    #[test]
    fn un_titre_en_attente_garde_sa_place_dans_l_ordre_du_compte_seulement() {
        let entries = strings(&["e1", "pending:p", "e2"]);
        let keys = strings(&["a", "p", "b"]);
        // « b » remonte en tête : Jellyfin reçoit ses deux entrées, sans l'attente.
        let told = plan(&entries, &keys, true, 2, 0).unwrap();
        assert_eq!(told.custom, strings(&["b", "a", "p"]));
        let jellyfin = told.jellyfin.unwrap();
        assert_eq!(jellyfin.entry_ids, strings(&["e2", "e1"]));
        assert_eq!(jellyfin.keys, strings(&["b", "a"]));
        assert_eq!(jellyfin.base, strings(&["a", "b"]));
        // L'attente descend : les entrées de Jellyfin ne bougent pas, rien à lui écrire.
        let told = plan(&entries, &keys, true, 1, 2).unwrap();
        assert_eq!(told.custom, strings(&["a", "b", "p"]));
        assert_eq!(told.jellyfin, None);
    }

    #[test]
    fn partagee_ou_non_modifiable_seul_l_ordre_du_compte_change() {
        let entries = strings(&["e1", "e2"]);
        let keys = strings(&["a", "b"]);
        let told = plan(&entries, &keys, false, 1, 0).unwrap();
        assert_eq!(told.custom, strings(&["b", "a"]));
        assert_eq!(told.jellyfin, None);
    }
}
