//! Les ONGLETS de la barre : (clé, libellé, adresse) tirés de la vue du moteur, et ce qui en tient
//! dans la place (`nav_overflow`).
use gpui::SharedString;
use tentacle_client::NavBarView;
use tentacle_gpui_kit::{Icon, i18n};

use crate::nav_overflow::Overflow;

/// Un onglet : (clé, libellé, adresse).
pub type Tab = (SharedString, SharedString, String);

/// Les onglets : (clé, libellé, adresse) — les chemins du web.
pub fn tab_entries(view: Option<&NavBarView>) -> Vec<(SharedString, SharedString, String)> {
    let Some(view) = view else {
        return vec![("tab-home".into(), i18n::tr("nav:home").into(), "/".to_owned())];
    };
    view.bar
        .iter()
        .filter_map(|key| {
            let (label, address) = match key.as_str() {
                "home" => (i18n::tr("nav:home"), "/".to_owned()),
                "recommendations" => (i18n::tr("nav:forYou"), "/recommendations".to_owned()),
                "watchlist" => (i18n::tr("common:myList"), "/watchlist".to_owned()),
                "favorites" => (i18n::tr("nav:myFavorites"), "/favorites".to_owned()),
                other => {
                    let library = view.libraries.iter().find(|library| library.key == other)?;
                    (library.name.clone(), format!("/library/{}", library.id))
                }
            };
            Some((
                SharedString::from(format!("tab-{key}")),
                SharedString::from(label),
                address,
            ))
        })
        .collect()
}

/// Les onglets montrés, et la clé et le libellé de l'onglet ACTIF abrité dans « Plus » (s'il y en a un).
/// Hors ligne : tous, « Plus » n'existe pas.
pub fn split(
    tabs: Vec<Tab>,
    offline: bool,
    current: &str,
    overflow: &Overflow,
) -> (Vec<Tab>, Option<(SharedString, SharedString)>) {
    if offline {
        return (tabs, None);
    }
    let labels: Vec<(SharedString, SharedString)> = tabs
        .iter()
        .map(|(key, label, _)| (key.clone(), label.clone()))
        .collect();
    let visible = overflow.visible(&labels).min(tabs.len());
    let sheltered = tabs[visible..]
        .iter()
        .find(|(_, _, address)| address == current)
        .map(|(key, label, _)| (key.clone(), label.clone()));
    let mut tabs = tabs;
    tabs.truncate(visible);
    (tabs, sheltered)
}

/// L'icône PLEINE de l'onglet actif abrité dans « Plus » (`NavTabs.tsx` : `overflowActive.icon`, en
/// `weight="fill"` à l'accent) — les icônes de `useNavDestinations.ts`. Une page d'extension y a
/// toujours la pièce de puzzle. PUR, testé.
pub fn sheltered_icon(key: &str, view: Option<&NavBarView>) -> Icon {
    match key {
        "tab-home" => Icon::HouseFill,
        "tab-recommendations" => Icon::SparkleFill,
        "tab-watchlist" => Icon::BookmarkSimpleFill,
        "tab-favorites" => Icon::HeartFill,
        _ if key.starts_with("tab-page-") => Icon::PuzzlePieceFill,
        _ => {
            let library = key
                .strip_prefix("tab-")
                .and_then(|key| view?.libraries.iter().find(|library| library.key == key));
            match library.and_then(|library| library.collection_type.as_deref()) {
                Some("movies") => Icon::FilmStripFill,
                Some("tvshows") => Icon::TelevisionFill,
                Some("boxsets") => Icon::StackFill,
                Some("homevideos") => Icon::FilmSlateFill,
                Some("music") => Icon::MusicNotesFill,
                Some("books") => Icon::BookOpenFill,
                _ => Icon::FolderOpenFill,
            }
        }
    }
}

#[cfg(test)]
mod sheltered_tests {
    use super::sheltered_icon;
    use tentacle_gpui_kit::Icon;

    #[test]
    fn plus_prend_l_icone_pleine_de_l_onglet_abrite() {
        assert_eq!(sheltered_icon("tab-home", None), Icon::HouseFill);
        assert_eq!(sheltered_icon("tab-page-seer.hub", None), Icon::PuzzlePieceFill);
        assert_eq!(sheltered_icon("tab-lib-inconnue", None), Icon::FolderOpenFill);
    }
}
