//! Les règles PURES du panneau « Plus » (`NavMorePanel.tsx`, `useNavDestinations.ts`) et de l'éditeur de
//! la barre (`navLayout.ts` : `nudge`, le glisser).
use tentacle_gpui_kit::icons::Icon;

/// Au-delà, les tuiles se tassent (`COMPACT_ABOVE`).
pub const COMPACT_ABOVE: usize = 9;

/// La bulle de l'épingle (`pinLabel` de `NavMorePanel.tsx`) : la clé selon qu'elle est posée.
pub fn pin_label_key(pinned: bool) -> &'static str {
    if pinned { "nav:unpinFromBar" } else { "nav:pinToBar" }
}

/// `libraryColumns` : 1, 2 (pour deux ou quatre) ou 3 colonnes.
pub fn library_columns(count: usize) -> u16 {
    match count {
        0 | 1 => 1,
        2 | 4 => 2,
        _ => 3,
    }
}

/// `libraryIcon` : l'icône d'une bibliothèque d'après son type Jellyfin.
pub fn library_icon(collection_type: Option<&str>) -> Icon {
    match collection_type {
        Some("movies") => Icon::FilmStrip,
        Some("tvshows") => Icon::Television,
        Some("boxsets") => Icon::Stack,
        Some("homevideos") => Icon::FilmSlate,
        Some("music") => Icon::MusicNotes,
        Some("books") => Icon::BookOpen,
        _ => Icon::FolderOpen,
    }
}

/// `nudge` : la destination monte ou descend d'un cran parmi les épinglées.
pub fn nudge(pinned: &[String], key: &str, delta: isize) -> Vec<String> {
    let mut next = pinned.to_vec();
    if let Some(at) = next.iter().position(|known| known == key) {
        let to = at as isize + delta;
        if (0..next.len() as isize).contains(&to) {
            next.swap(at, to as usize);
        }
    }
    next
}

/// Glisser : la destination prend la place de celle qu'on survole.
pub fn moved(pinned: &[String], key: &str, onto: &str) -> Vec<String> {
    let mut next: Vec<String> = pinned.iter().filter(|known| *known != key).cloned().collect();
    let at = next.iter().position(|known| known == onto).unwrap_or(next.len());
    let after = pinned.iter().position(|known| known == key) < pinned.iter().position(|known| known == onto);
    next.insert(if after { at + 1 } else { at }.min(next.len()), key.to_owned());
    next
}

#[cfg(test)]
mod tests {
    use super::{library_columns, library_icon, moved, nudge, pin_label_key};
    use tentacle_gpui_kit::icons::Icon;

    #[test]
    fn two_or_four_libraries_sit_in_two_columns() {
        assert_eq!([1, 2, 3, 4, 5, 9].map(library_columns), [1, 2, 3, 2, 3, 3]);
    }

    #[test]
    fn l_epingle_dit_ce_qu_elle_fera() {
        assert_eq!(pin_label_key(true), "nav:unpinFromBar");
        assert_eq!(pin_label_key(false), "nav:pinToBar");
    }

    #[test]
    fn an_unknown_library_type_is_a_folder() {
        assert_eq!(library_icon(Some("tvshows")), Icon::Television);
        assert_eq!(library_icon(None), Icon::FolderOpen);
    }

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|key| (*key).to_owned()).collect()
    }

    #[test]
    fn monter_descendre_glisser() {
        let bar = keys(&["home", "lib-a", "lib-b"]);
        assert_eq!(nudge(&bar, "lib-a", -1), keys(&["lib-a", "home", "lib-b"]));
        assert_eq!(nudge(&bar, "home", -1), bar, "la première ne monte pas");
        assert_eq!(moved(&bar, "home", "lib-b"), keys(&["lib-a", "lib-b", "home"]));
        assert_eq!(moved(&bar, "lib-b", "home"), keys(&["lib-b", "home", "lib-a"]));
    }
}
