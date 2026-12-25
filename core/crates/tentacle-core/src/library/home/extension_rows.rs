//! LES RANGÉES D'EXTENSION de l'accueil : ce qu'une extension pose sur l'accueil (`views.slots`, lieu
//! `home`) est une rangée comme les autres — on la montre ou non, on la déplace.
//!
//! Le document du compte (`home-layout`) les garde À PART des autres (`extensionRows`), chacune avec la
//! rangée qui la précède : une clé inconnue dans `rows` ferait refuser toute la mise en page par un
//! client d'avant, qui la vérifie avant de l'écrire. Un client d'avant ne voit donc rien de nouveau ; il
//! réécrit la mise en page sans elles, et le serveur garde les leurs (capacité `home.extensionRows`).
//! Aucun nom d'extension ici.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::layout::{HomeRowDescriptor, visible_home_rows};

/// La capacité du serveur qui garde ces rangées.
pub const EXTENSION_ROWS_CAPABILITY: &str = "home.extensionRows";
const PREFIX: &str = "extension:";

/// Une rangée d'extension telle que le compte la garde.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct HomeExtensionRow {
    /// `extension:<identifiant>`.
    pub key: String,
    pub enabled: bool,
    /// La rangée juste avant elle (d'extension ou non) ; `null` : elle ouvre la liste.
    #[serde(default)]
    pub after: Option<String>,
}

/// La clé de la rangée de cette extension.
pub fn row_key(plugin_id: &str) -> String {
    format!("{PREFIX}{plugin_id}")
}

/// L'extension d'une rangée ; `None` : ce n'est pas une rangée d'extension.
pub fn plugin_of(key: &str) -> Option<&str> {
    key.strip_prefix(PREFIX).filter(|id| !id.is_empty())
}

/// Toutes les rangées, celles des extensions à leur place. Celle dont la voisine n'est plus là va au bout.
pub fn arranged(rows: &[HomeRowDescriptor], kept: &[HomeExtensionRow]) -> Vec<HomeRowDescriptor> {
    let mut out = rows.to_vec();
    for row in kept {
        if plugin_of(&row.key).is_none() || out.iter().any(|known| known.key == row.key) {
            continue;
        }
        let at = match &row.after {
            None => 0,
            Some(after) => out
                .iter()
                .position(|known| &known.key == after)
                .map_or(out.len(), |at| at + 1),
        };
        out.insert(
            at,
            HomeRowDescriptor {
                key: row.key.clone(),
                enabled: row.enabled,
            },
        );
    }
    out
}

/// Celles que ce serveur sait servir ; une rangée d'extension est servie par l'extension, elle passe toujours.
pub fn visible(
    rows: &[HomeRowDescriptor],
    catalog: Option<&[HomeRowDescriptor]>,
    capabilities: &[String],
) -> Vec<HomeRowDescriptor> {
    let served =
        |row: &HomeRowDescriptor| !visible_home_rows(std::slice::from_ref(row), catalog, Some(capabilities)).is_empty();
    rows.iter()
        .filter(|row| plugin_of(&row.key).is_some() || served(row))
        .cloned()
        .collect()
}

/// Où l'éditeur montre une rangée que personne n'a réglée : après la dernière allumée, là où l'accueil la montre.
pub fn unset_at(rows: &[HomeRowDescriptor]) -> usize {
    rows.iter().rposition(|row| row.enabled).map_or(rows.len(), |at| at + 1)
}

/// Une liste éditée, séparée : les rangées ordinaires, et celles des extensions avec leur voisine. `kept` : ce
/// que le compte gardait. Celle d'une extension absente aujourd'hui y reste telle quelle ; celle que personne
/// n'a réglée, allumée et sans rangée allumée après elle, n'y entre pas — elle viendra toujours en dernier, quoi
/// qu'il arrive avant elle.
pub fn separated(
    edited: &[HomeRowDescriptor],
    kept: &[HomeExtensionRow],
) -> (Vec<HomeRowDescriptor>, Vec<HomeExtensionRow>) {
    let is_extension = |row: &HomeRowDescriptor| plugin_of(&row.key).is_some();
    let known = |row: &HomeRowDescriptor| kept.iter().any(|known| known.key == row.key);
    let mut last = true;
    let mut unset: Vec<&str> = Vec::new();
    for row in edited.iter().rev() {
        if last && row.enabled && is_extension(row) && !known(row) {
            unset.push(&row.key);
        } else if row.enabled || is_extension(row) {
            last = false;
        }
    }
    let mut extensions = Vec::new();
    let mut before: Option<&str> = None;
    for row in edited.iter().filter(|row| !unset.contains(&row.key.as_str())) {
        if is_extension(row) {
            extensions.push(HomeExtensionRow {
                key: row.key.clone(),
                enabled: row.enabled,
                after: before.map(str::to_owned),
            });
        }
        before = Some(&row.key);
    }
    let absent = kept
        .iter()
        .filter(|row| !edited.iter().any(|shown| shown.key == row.key));
    extensions.extend(absent.cloned());
    let rows = edited.iter().filter(|row| !is_extension(row)).cloned().collect();
    (rows, extensions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(keys: &[&str]) -> Vec<HomeRowDescriptor> {
        keys.iter()
            .map(|key| HomeRowDescriptor {
                key: key.trim_start_matches('!').to_owned(),
                enabled: !key.starts_with('!'),
            })
            .collect()
    }

    fn keys(rows: &[HomeRowDescriptor]) -> Vec<&str> {
        rows.iter().map(|row| row.key.as_str()).collect()
    }

    #[test]
    fn what_is_edited_is_what_comes_back() {
        for list in [
            &["extension:a", "resume", "extension:b", "!extension:c", "watchlist"][..],
            &["resume", "watchlist", "!extension:a"],
            &["extension:b", "extension:a", "resume"],
        ] {
            let edited = rows(list);
            let (plain, extensions) = separated(&edited, &[]);
            assert!(plain.iter().all(|row| plugin_of(&row.key).is_none()));
            assert_eq!(arranged(&plain, &extensions), edited);
        }
    }

    #[test]
    fn a_row_nobody_set_stays_at_the_end() {
        for list in [
            &["watchlist", "resume", "extension:a"][..],
            &["resume", "extension:a", "extension:b", "!watched"],
        ] {
            assert_eq!(separated(&rows(list), &[]).1, []);
        }
        assert_eq!(unset_at(&rows(&["resume", "watchlist", "!watched", "!favorites"])), 2);
        // Éteinte ou montée, elle est réglée ; réglée une fois, elle le reste, même ramenée au bout.
        let (_, off) = separated(&rows(&["resume", "!extension:a"]), &[]);
        assert_eq!((off.len(), off[0].enabled), (1, false));
        // Une rangée allumée sous elle : sa place est un choix.
        let (_, above) = separated(&rows(&["resume", "extension:a", "!watched", "watchlist"]), &[]);
        assert_eq!(above[0].after.as_deref(), Some("resume"));
        let (_, back) = separated(&rows(&["resume", "extension:a"]), &off);
        assert_eq!((back.len(), back[0].enabled), (1, true));
    }

    #[test]
    fn it_follows_its_neighbor_when_a_client_of_before_moves_the_rows() {
        let (_, extensions) = separated(&rows(&["resume", "extension:a", "watchlist", "watched"]), &[]);
        let moved = arranged(&rows(&["watched", "resume", "watchlist"]), &extensions);
        assert_eq!(keys(&moved), ["watched", "resume", "extension:a", "watchlist"]);
        // Sa voisine a disparu (une bibliothèque retirée) : au bout.
        let gone = arranged(&rows(&["watchlist", "watched"]), &extensions);
        assert_eq!(keys(&gone), ["watchlist", "watched", "extension:a"]);
    }

    #[test]
    fn an_extension_that_is_away_keeps_its_setting() {
        let kept = [HomeExtensionRow {
            key: "extension:partie".into(),
            enabled: false,
            after: Some("resume".into()),
        }];
        let (_, extensions) = separated(&rows(&["watchlist", "resume"]), &kept);
        assert_eq!(extensions, kept);
    }

    #[test]
    fn only_the_rows_of_the_server_answer_to_its_catalog() {
        let shown = visible(
            &rows(&["resume", "extension:a", "reco:forYou"]),
            Some(&rows(&["resume"])),
            &[],
        );
        assert_eq!(keys(&shown), ["resume", "extension:a"]);
    }
}
