//! LE TRI d'une bibliothèque : ceux de Jellyfin, et la COULEUR, qui se range sur l'appareil. Dans l'état de la
//! barre c'est un tri comme un autre (`Color`) ; au moteur, la demande part par titre (`wire`).
//!
//! Le dernier tri choisi se retient par bibliothèque, sur l'appareil ; d'office, la couleur.
use gpui::App;
use tentacle_client::LibraryBrowseState;
use tentacle_gpui_kit::device;

pub const COLOR: &str = "Color";
/// Réglage de l'appareil : un par bibliothèque (`tentacle_library_sort_<id>` = « Color:Ascending »).
const KEPT: &str = "tentacle_library_sort_";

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

/// Ma liste et Mes favoris : ce que le moteur sait y trier.
pub const LIST_SORTS: [SortChoice; 4] = [
    ("DateCreated", "mue:library.sortAdded", "Descending"),
    ("SortName", "mue:library.sortTitle", "Ascending"),
    ("CommunityRating", "mue:library.sortRating", "Descending"),
    ("ProductionYear", "mue:library.sortYear", "Descending"),
];

/// Le tri de Ma liste que le serveur note (`lists::matches`).
pub const MATCH: &str = "Recommended";
/// Les mêmes, quand le serveur sait noter la liste.
pub const MATCHED_SORTS: [SortChoice; 5] = [
    (MATCH, "mue:library.sortMatch", "Descending"),
    LIST_SORTS[0],
    LIST_SORTS[1],
    LIST_SORTS[2],
    LIST_SORTS[3],
];

pub fn by_match(state: &LibraryBrowseState) -> bool {
    state.sort_by == MATCH
}

pub fn by_color(state: &LibraryBrowseState) -> bool {
    state.sort_by == COLOR
}

/// L'état tel que le moteur le comprend. PUR.
pub fn wire(state: &LibraryBrowseState) -> LibraryBrowseState {
    let mut wired = state.clone();
    if by_color(state) || by_match(state) {
        let office = LibraryBrowseState::default();
        (wired.sort_by, wired.sort_order) = (office.sort_by, office.sort_order);
    }
    wired
}

/// L'état d'arrivée d'une bibliothèque : aucun filtre, le tri retenu ici.
pub fn arrival(library: &str, cx: &App) -> LibraryBrowseState {
    read(device::get(&format!("{KEPT}{library}"), cx).as_deref())
}

/// PUR.
fn read(kept: Option<&str>) -> LibraryBrowseState {
    let (by, order) = kept
        .and_then(|text| text.split_once(':'))
        .and_then(|(by, order)| {
            let known = LIBRARY_SORTS.iter().find(|(known, ..)| *known == by)?;
            Some((
                known.0,
                if order == "Descending" {
                    "Descending"
                } else {
                    "Ascending"
                },
            ))
        })
        .unwrap_or((COLOR, "Ascending"));
    LibraryBrowseState {
        sort_by: by.to_owned(),
        sort_order: order.to_owned(),
        ..LibraryBrowseState::default()
    }
}

pub fn keep(library: &str, state: &LibraryBrowseState, cx: &App) {
    let value = format!("{}:{}", state.sort_by, state.sort_order);
    device::set(&format!("{KEPT}{library}"), &value, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_opens_by_color_until_another_sort_is_chosen() {
        assert!(by_color(&read(None)));
        assert!(by_color(&read(Some("n'importe quoi"))));
        assert!(by_color(&read(Some("Inconnu:Descending"))));
        let kept = read(Some("ProductionYear:Descending"));
        assert_eq!(
            (kept.sort_by.as_str(), kept.sort_order.as_str()),
            ("ProductionYear", "Descending")
        );
    }

    #[test]
    fn the_engine_never_hears_of_the_color() {
        let state = LibraryBrowseState {
            rating_min: Some(7.0),
            sort_order: "Descending".to_owned(),
            ..read(None)
        };
        let wired = wire(&state);
        assert_eq!(
            (wired.sort_by.as_str(), wired.sort_order.as_str()),
            ("SortName", "Ascending")
        );
        assert_eq!(wired.rating_min, Some(7.0));
        assert_eq!(wire(&read(None)), LibraryBrowseState::default());
    }
}
