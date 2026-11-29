//! OÙ S'OUVRE UNE BIBLIOTHÈQUE — règle de Damien (15/11, C-26) : une bibliothèque de
//! MUSIQUE s'ouvre TOUJOURS dans Octave (sa bibliothèque), jamais dans la grille de films de
//! Tentacle — avec un serveur Tentacle comme connecté en direct à Jellyfin. Le type de
//! collection décide ; l'onglet de la barre, « Tout voir » d'une rangée et l'adresse
//! `/library/<id>` suivent tous cette règle, aucun écran ne la refait.
//!
//! Et, comme la référence (D-15, 16/11), Tentacle ne MONTRE que les bibliothèques qu'il sait
//! montrer (`is_supported_library`) : la musique, les listes de lecture, les collections n'y
//! paraissent nulle part — ni barre, ni « Plus », ni accueil, ni page. Le serveur Tentacle trie
//! déjà `Users/{id}/Views` dans son proxy ; le moteur refait le même tri pour le mode DIRECT.

use crate::jellyfin::models::LibraryView;
use crate::library::nav_bar::NavBarLibrary;
use crate::library::remote::home_page::HomeRowLibrary;

/// Une bibliothèque de ce type (`CollectionType` de Jellyfin) s'ouvre-t-elle dans Octave ?
pub fn opens_in_octave(collection_type: Option<&str>) -> bool {
    collection_type.is_some_and(|kind| kind.eq_ignore_ascii_case("music"))
}

/// `isSupportedLibrary` (`apps/backend/src/routes/jellyfinProxy/libraryViews.ts`) : des films,
/// des séries, et les deux mélangés — la bibliothèque SANS type (ou `mixed`), seulement pour un
/// vrai dossier de bibliothèque (`CollectionFolder` : les chaînes d'extension arrivent elles
/// aussi sans type). Les vues regroupées (`UserView` en `movies` / `tvshows`) passent par leur type.
pub fn is_supported_library(kind: Option<&str>, collection_type: Option<&str>) -> bool {
    let collection = collection_type.unwrap_or("").to_ascii_lowercase();
    if collection == "movies" || collection == "tvshows" {
        return true;
    }
    (collection.is_empty() || collection == "mixed") && kind == Some("CollectionFolder")
}

/// `keepSupportedLibraries` : les vues brutes de `Users/{id}/Views`, réduites à celles que
/// Tentacle sait montrer ; une vue illisible est écartée.
pub fn supported_library_views(raw: Vec<serde_json::Value>) -> Vec<LibraryView> {
    raw.into_iter()
        .filter(|view| {
            let text = |name: &str| view.get(name).and_then(serde_json::Value::as_str);
            is_supported_library(text("Type"), text("CollectionType"))
        })
        .filter_map(|view| serde_json::from_value(view).ok())
        .collect()
}

impl LibraryView {
    /// La bibliothèque s'ouvre dans Octave (musique), sinon dans sa grille.
    pub fn opens_in_octave(&self) -> bool {
        opens_in_octave(self.collection_type.as_deref())
    }
}

impl HomeRowLibrary {
    /// « Tout voir » de sa rangée mène à Octave (musique), sinon à sa grille.
    pub fn opens_in_octave(&self) -> bool {
        opens_in_octave(self.collection_type.as_deref())
    }
}

impl NavBarLibrary {
    /// Son onglet et sa tuile du menu « Plus » mènent à Octave (musique), sinon à sa grille.
    pub fn opens_in_octave(&self) -> bool {
        opens_in_octave(self.collection_type.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_music_library_opens_in_octave() {
        assert!(opens_in_octave(Some("music")));
        assert!(opens_in_octave(Some("Music")));
        for other in [
            Some("movies"),
            Some("tvshows"),
            Some("boxsets"),
            Some("musicvideos"),
            None,
        ] {
            assert!(!opens_in_octave(other), "{other:?}");
        }
    }

    /// Les cas de `libraryViews.test.ts` (backend), à la lettre.
    #[test]
    fn only_movies_series_and_mixed_libraries_are_shown() {
        let shown = |kind: &str, collection: Option<&str>| is_supported_library(Some(kind), collection);
        assert!(shown("CollectionFolder", Some("movies")));
        assert!(shown("CollectionFolder", Some("tvshows")));
        assert!(shown("CollectionFolder", Some("TvShows")));
        assert!(shown("UserView", Some("movies")));
        assert!(shown("CollectionFolder", None));
        assert!(shown("CollectionFolder", Some("mixed")));
        for collection in [
            "music",
            "playlists",
            "boxsets",
            "musicvideos",
            "books",
            "homevideos",
            "livetv",
        ] {
            assert!(!shown("CollectionFolder", Some(collection)), "{collection}");
        }
        assert!(!shown("Channel", None), "une chaîne d'extension sans type");
        assert!(!is_supported_library(None, None));
    }

    #[test]
    fn the_raw_views_keep_only_what_tentacle_shows() {
        let raw = serde_json::json!([
            { "Id": "f", "Name": "Films", "Type": "CollectionFolder", "CollectionType": "movies" },
            { "Id": "m", "Name": "Musique", "Type": "CollectionFolder", "CollectionType": "music" },
            { "Id": "p", "Name": "Listes de lecture", "Type": "ManualPlaylistsFolder", "CollectionType": "playlists" },
            { "Id": "x", "Name": "Mixte", "Type": "CollectionFolder" },
        ]);
        let views = supported_library_views(serde_json::from_value(raw).unwrap());
        let ids: Vec<&str> = views.iter().map(|view| view.id.as_str()).collect();
        assert_eq!(ids, ["f", "x"]);
    }

    #[test]
    fn a_library_and_its_home_row_say_the_same() {
        let view: LibraryView =
            serde_json::from_value(serde_json::json!({ "Id": "m", "Name": "Musique", "CollectionType": "music" }))
                .unwrap();
        assert!(view.opens_in_octave());
        let row = HomeRowLibrary {
            id: "f".to_owned(),
            name: "Films".to_owned(),
            collection_type: Some("movies".to_owned()),
        };
        assert!(!row.opens_in_octave());
    }
}
