//! LE TRI d'une bibliothèque : ceux de Jellyfin, et la COULEUR, qui se range sur l'appareil. Dans l'état de la
//! barre c'est un tri comme un autre (`Color`) ; à Jellyfin, la demande part par titre (`wire`).
//!
//! Le dernier tri choisi se retient par bibliothèque, sur l'appareil ; d'office, la couleur. Ma liste se
//! range aussi par les goûts du compte (`MATCH`) : c'est le serveur qui la note.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::library::catalog::browse::BrowseState;

pub const COLOR: &str = "Color";
/// Le tri de Ma liste que le serveur note.
pub const MATCH: &str = "Recommended";
/// Réglage d'un ordinateur : un par bibliothèque (`tentacle_library_sort_<id>` = « Color:Ascending »).
const KEPT: &str = "tentacle_library_sort_";
/// Le même sur un téléphone, d'une seule clé : le moteur n'y écrit que des clés dites d'avance
/// (`{ "<id>": "Color:Ascending" }`). L'une et l'autre traversent : elles ne se renomment pas.
const KEPT_TOGETHER: &str = "tentacle_library_sorts";

/// Un tri offert : sa valeur, son libellé, son sens d'origine.
pub type SortChoice = (&'static str, &'static str, &'static str);

pub const LIBRARY_SORTS: [SortChoice; 6] = [
    (COLOR, "mue:library.sortColor", "Ascending"),
    ("DateCreated", "mue:library.sortAdded", "Descending"),
    ("SortName", "mue:library.sortTitle", "Ascending"),
    ("CommunityRating", "mue:library.sortRating", "Descending"),
    ("ProductionYear", "mue:library.sortYear", "Descending"),
    ("Runtime", "mue:library.sortLength", "Ascending"),
];

/// Ma liste et Mes favoris : ce qui s'y trie en mémoire.
pub const LIST_SORTS: [SortChoice; 4] = [
    ("DateCreated", "mue:library.sortAdded", "Descending"),
    ("SortName", "mue:library.sortTitle", "Ascending"),
    ("CommunityRating", "mue:library.sortRating", "Descending"),
    ("ProductionYear", "mue:library.sortYear", "Descending"),
];

const MATCH_SORT: SortChoice = (MATCH, "mue:library.sortMatch", "Descending");

/// Les mêmes, quand le serveur sait noter la liste.
pub const MATCHED_SORTS: [SortChoice; 5] = [MATCH_SORT, LIST_SORTS[0], LIST_SORTS[1], LIST_SORTS[2], LIST_SORTS[3]];

/// Un tri offert, tel qu'il traverse la porte.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallSort {
    pub by: String,
    /// La clé i18n de son nom.
    pub label: String,
    /// Le sens où il se choisit d'abord.
    pub order: String,
}

impl From<SortChoice> for WallSort {
    fn from((by, label, order): SortChoice) -> Self {
        Self {
            by: by.to_owned(),
            label: label.to_owned(),
            order: order.to_owned(),
        }
    }
}

pub fn library_sorts() -> Vec<WallSort> {
    LIBRARY_SORTS.into_iter().map(Into::into).collect()
}

/// Les tris d'une liste ; `matched` : le serveur sait la noter.
pub fn list_sorts(matched: bool) -> Vec<WallSort> {
    let offered: &[SortChoice] = if matched { &MATCHED_SORTS } else { &LIST_SORTS };
    offered.iter().copied().map(Into::into).collect()
}

pub fn by_match(state: &BrowseState) -> bool {
    state.sort_by == MATCH
}

pub fn by_color(state: &BrowseState) -> bool {
    state.sort_by == COLOR
}

/// L'état tel que Jellyfin (et le tri en mémoire) le comprend. PUR.
pub fn wire(state: &BrowseState) -> BrowseState {
    let mut wired = state.clone();
    if by_color(state) || by_match(state) {
        let office = BrowseState::default();
        (wired.sort_by, wired.sort_order) = (office.sort_by, office.sort_order);
    }
    wired
}

/// La clé où un ordinateur garde le tri d'une bibliothèque.
pub fn kept_key(library: &str) -> String {
    format!("{KEPT}{library}")
}

/// L'état d'arrivée d'une bibliothèque, d'après ce que l'appareil garde. PUR.
pub fn read(kept: Option<&str>) -> BrowseState {
    let (by, order) = kept
        .and_then(|text| text.split_once(':'))
        .and_then(|(by, order)| {
            let known = LIBRARY_SORTS.iter().find(|(known, ..)| *known == by)?;
            let order = if order == "Descending" {
                "Descending"
            } else {
                "Ascending"
            };
            Some((known.0, order))
        })
        .unwrap_or((COLOR, "Ascending"));
    BrowseState {
        sort_by: by.to_owned(),
        sort_order: order.to_owned(),
        ..BrowseState::default()
    }
}

/// Ce que l'appareil garde d'un tri. PUR.
pub fn written(state: &BrowseState) -> String {
    format!("{}:{}", state.sort_by, state.sort_order)
}

/// Une liste s'ouvre du plus récent au plus ancien.
pub fn list_arrival() -> BrowseState {
    let (by, _, order) = LIST_SORTS[0];
    BrowseState {
        sort_by: by.to_owned(),
        sort_order: order.to_owned(),
        ..BrowseState::default()
    }
}

async fn together(context: &CoreContext) -> BTreeMap<String, String> {
    let kept = context.services.store.get(KEPT_TOGETHER).await.ok().flatten();
    kept.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// L'état d'arrivée d'une bibliothèque sur ce téléphone.
pub async fn arrival(context: &CoreContext, library: &str) -> BrowseState {
    read(together(context).await.get(library).map(String::as_str))
}

/// Garde le tri d'une bibliothèque. Un stockage refusé ne coûte que le souvenir.
pub async fn keep(context: &CoreContext, library: &str, state: &BrowseState) {
    let mut sorts = together(context).await;
    sorts.insert(library.to_owned(), written(state));
    let _ = context.services.store.set_json(KEPT_TOGETHER, &sorts).await;
}

/// Une recherche ou des filtres posés (le tri n'en est pas un). PUR.
pub fn narrowed(state: &BrowseState) -> bool {
    let bare = BrowseState {
        sort_by: state.sort_by.clone(),
        sort_order: state.sort_order.clone(),
        ..BrowseState::default()
    };
    *state != bare
}
