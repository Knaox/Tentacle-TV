//! LE TRI d'une bibliothèque : la règle est au moteur (`library::wall::sort`), le souvenir dans les réglages de cet
//! ordinateur (`device`), relu pendant le dessin.
use gpui::App;
use tentacle_client::LibraryBrowseState;
pub use tentacle_client::wall::sort::{
    COLOR, LIBRARY_SORTS, LIST_SORTS, MATCHED_SORTS, SortChoice, by_color, by_match, wire,
};
use tentacle_client::wall::sort::{kept_key, read, written};
use tentacle_gpui_kit::device;

/// L'état d'arrivée d'une bibliothèque : aucun filtre, le tri retenu ici.
pub fn arrival(library: &str, cx: &App) -> LibraryBrowseState {
    read(device::get(&kept_key(library), cx).as_deref())
}

pub fn keep(library: &str, state: &LibraryBrowseState, cx: &App) {
    device::set(&kept_key(library), &written(state), cx);
}
