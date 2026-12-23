//! Les règles PURES de la navigation : l'icône d'une destination, et l'ordre que l'éditeur en donne
//! (`navLayout.ts` : `nudge`, le glisser).
use tentacle_gpui_kit::icons::Icon;

/// `libraryIcon` : l'icône d'une bibliothèque d'après son type Jellyfin.
pub fn library_icon(collection_type: Option<&str>) -> Icon {
    match collection_type {
        Some("movies") => Icon::FilmSlate,
        Some("tvshows") => Icon::Television,
        Some("boxsets") => Icon::Stack,
        Some("homevideos") => Icon::FilmStrip,
        Some("music") => Icon::MusicNotes,
        Some("books") => Icon::BookOpen,
        _ => Icon::FolderOpen,
    }
}

/// L'icône PLEINE de l'entrée courante. Sans dessin plein, la même.
pub fn filled_icon(icon: Icon) -> Icon {
    match icon {
        Icon::House => Icon::HouseFill,
        Icon::Sparkle => Icon::SparkleFill,
        Icon::BookmarkSimple => Icon::BookmarkSimpleFill,
        Icon::Heart => Icon::HeartFill,
        Icon::FilmStrip => Icon::FilmStripFill,
        Icon::FilmSlate => Icon::FilmSlateFill,
        Icon::Television => Icon::TelevisionFill,
        Icon::Stack => Icon::StackFill,
        Icon::MusicNotes => Icon::MusicNotesFill,
        Icon::BookOpen => Icon::BookOpenFill,
        Icon::FolderOpen => Icon::FolderOpenFill,
        Icon::PuzzlePiece => Icon::PuzzlePieceFill,
        other => other,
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
    use super::{filled_icon, library_icon, moved, nudge};
    use tentacle_gpui_kit::icons::Icon;

    #[test]
    fn an_unknown_library_type_is_a_folder() {
        assert_eq!(library_icon(Some("tvshows")), Icon::Television);
        assert_eq!(library_icon(None), Icon::FolderOpen);
        assert_eq!(filled_icon(library_icon(None)), Icon::FolderOpenFill);
        assert_eq!(filled_icon(Icon::Compass), Icon::Compass);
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
