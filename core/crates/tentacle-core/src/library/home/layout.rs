//! La MISE EN PAGE de l'accueil — quelles rangées, dans quel ordre. Portage à
//! l'identique de `packages/api-client/src/utils/homeRows.ts`.
//!
//! Une rangée est une clé (`resume`, `reco:forYou`, `library:<id>`…) et un
//! interrupteur. Les clés traversent le réseau (préférence du compte,
//! `/api/preferences/home-layout`) : elles ne se renomment pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct HomeRowDescriptor {
    pub key: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryRef {
    pub id: String,
    pub name: String,
}

const LIBRARY_PREFIX: &str = "library:";

/// La mise en page gardée, réconciliée avec les bibliothèques du compte : les
/// doublons et les bibliothèques disparues tombent, les nouvelles entrent
/// (allumées), et ce que le catalogue du serveur offre de plus s'ajoute, éteint.
pub fn reconcile_home_rows(
    stored: &[HomeRowDescriptor],
    libraries: &[LibraryRef],
    anchor_new_libraries: bool,
    catalog: Option<&[HomeRowDescriptor]>,
) -> Vec<HomeRowDescriptor> {
    let mut out: Vec<HomeRowDescriptor> = Vec::new();
    for row in stored {
        if out.iter().any(|kept| kept.key == row.key) {
            continue;
        }
        if let Some(id) = row.key.strip_prefix(LIBRARY_PREFIX)
            && !libraries.iter().any(|library| library.id == id)
        {
            continue;
        }
        out.push(row.clone());
    }
    let seen = |key: &str| out.iter().any(|row| row.key == key);
    let mut missing: Vec<HomeRowDescriptor> = Vec::new();
    for library in libraries {
        let key = format!("{LIBRARY_PREFIX}{}", library.id);
        if !seen(&key) {
            missing.push(HomeRowDescriptor { key, enabled: true });
        }
    }
    let appended: Vec<HomeRowDescriptor> = catalog
        .unwrap_or(&[])
        .iter()
        .filter(|row| !seen(&row.key))
        .map(|row| HomeRowDescriptor {
            key: row.key.clone(),
            enabled: false,
        })
        .collect();
    let mut placed = place_libraries(out, missing, anchor_new_libraries);
    placed.extend(appended);
    placed
}

/// Les nouvelles bibliothèques : au bout, ou ANCRÉES avant « Déjà vu » / « Ma
/// liste », sinon après « Pour vous ».
fn place_libraries(
    mut out: Vec<HomeRowDescriptor>,
    missing: Vec<HomeRowDescriptor>,
    anchor_new_libraries: bool,
) -> Vec<HomeRowDescriptor> {
    if missing.is_empty() {
        return out;
    }
    let at = if !anchor_new_libraries {
        out.len()
    } else {
        out.iter()
            .position(|row| row.key == "watched" || row.key == "watchlist")
            .or_else(|| out.iter().position(|row| row.key == "reco:forYou").map(|at| at + 1))
            .unwrap_or(out.len())
    };
    out.splice(at..at, missing);
    out
}

/// Le serveur sait-il servir cette rangée ? Sans catalogue (serveur d'avant) : oui.
pub fn is_home_row_available(key: &str, catalog: Option<&[HomeRowDescriptor]>) -> bool {
    match catalog {
        None => true,
        Some(catalog) => key.starts_with(LIBRARY_PREFIX) || catalog.iter().any(|row| row.key == key),
    }
}

/// Les rangées qui exigent une capacité du serveur.
pub const HOME_ROW_CAPABILITIES: [(&str, &str); 1] = [("reco:forYouMovies", "reco.moviesRow")];

/// La rangée est-elle OFFERTE ? Celle qui exige une capacité ne l'est que si
/// le serveur la déclare (sans déclaration connue : non).
pub fn is_home_row_offered(key: &str, capabilities: Option<&[String]>) -> bool {
    match HOME_ROW_CAPABILITIES.iter().find(|(row, _)| *row == key) {
        None => true,
        Some((_, required)) => capabilities.is_some_and(|declared| declared.iter().any(|name| name == required)),
    }
}

pub fn visible_home_rows(
    rows: &[HomeRowDescriptor],
    catalog: Option<&[HomeRowDescriptor]>,
    capabilities: Option<&[String]>,
) -> Vec<HomeRowDescriptor> {
    rows.iter()
        .filter(|row| is_home_row_available(&row.key, catalog))
        .filter(|row| capabilities.is_none() || is_home_row_offered(&row.key, capabilities))
        .cloned()
        .collect()
}

/// La clé d'une rangée de recommandation telle que la page reco la sert :
/// celle de la mise en page sans son préfixe `reco:`.
pub fn served_reco_key(layout_key: &str) -> &str {
    layout_key.strip_prefix("reco:").unwrap_or(layout_key)
}

/// La mise en page ENTIÈRE après une édition de sa partie visible : les
/// rangées que ce serveur ne sait pas servir gardent leur place, chacune
/// après la rangée visible qui la précédait.
pub fn merge_hidden_home_rows(
    full: &[HomeRowDescriptor],
    visible: &[HomeRowDescriptor],
    catalog: Option<&[HomeRowDescriptor]>,
) -> Vec<HomeRowDescriptor> {
    let hidden: Vec<&HomeRowDescriptor> = full
        .iter()
        .filter(|row| !is_home_row_available(&row.key, catalog))
        .collect();
    if hidden.is_empty() {
        return visible.to_vec();
    }
    // L'ancre d'une rangée cachée : la dernière visible avant elle (`None` : en tête).
    // Une clé en double garde sa DERNIÈRE ancre (`Map.set`).
    let mut anchors: Vec<(&str, Option<&str>)> = Vec::new();
    let mut last_visible: Option<&str> = None;
    for row in full {
        if is_home_row_available(&row.key, catalog) {
            last_visible = Some(&row.key);
        } else if let Some(entry) = anchors.iter_mut().find(|(key, _)| *key == row.key) {
            entry.1 = last_visible;
        } else {
            anchors.push((&row.key, last_visible));
        }
    }
    let anchor_of = |key: &str| {
        anchors
            .iter()
            .find(|(known, _)| *known == key)
            .and_then(|(_, anchor)| *anchor)
    };
    let mut out: Vec<HomeRowDescriptor> = hidden
        .iter()
        .filter(|row| anchor_of(&row.key).is_none())
        .map(|row| (*row).clone())
        .collect();
    for row in visible {
        out.push(row.clone());
        for hidden_row in &hidden {
            if anchor_of(&hidden_row.key) == Some(row.key.as_str()) {
                out.push((*hidden_row).clone());
            }
        }
    }
    // Celles dont l'ancre n'est plus visible vont au bout. L'ensemble des
    // rangées placées est figé AVANT cette boucle, comme dans le TypeScript :
    // une clé cachée en double y entre deux fois.
    let placed: Vec<String> = out.iter().map(|row| row.key.clone()).collect();
    for hidden_row in &hidden {
        if !placed.contains(&hidden_row.key) {
            out.push((*hidden_row).clone());
        }
    }
    out
}

/// La première rangée de recommandation ALLUMÉE que la page reco sert.
pub fn first_served_reco_row_key(rows: &[HomeRowDescriptor], served_row_keys: &[String]) -> Option<String> {
    rows.iter()
        .find(|row| row.enabled && served_row_keys.iter().any(|key| row.key == format!("reco:{key}")))
        .map(|row| row.key.clone())
}

/// Déplace une rangée ; un geste hors bornes ne change rien.
pub fn move_row(rows: &[HomeRowDescriptor], from: i64, to: i64) -> Vec<HomeRowDescriptor> {
    let len = rows.len() as i64;
    let mut next = rows.to_vec();
    if from == to || from < 0 || to < 0 || from >= len || to >= len {
        return next;
    }
    let moved = next.remove(from as usize);
    next.insert(to as usize, moved);
    next
}
