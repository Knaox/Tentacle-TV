//! La rubrique « Musique · Octave » de la fiche d'un compte — portage de
//! `apps/web/src/components/admin/users/octaveRights/octaveRightsModel.ts`
//! (gelé) et de la règle des types nommés de `LibrariesBody.tsx`. Règles PURES :
//! quelles bibliothèques sont de la musique, ce que le compte en voit, l'état en
//! une ligne. Les bibliothèques de musique sont celles que Jellyfin range en
//! `CollectionType = music` — celles qu'Octave lit.

use serde_json::Value;

use super::NamedLibrary;
use super::summary::SummaryPart;

/// Les types de bibliothèques que la fiche nomme (`userRights:libraries.types.*`).
const NAMED_TYPES: [&str; 9] = [
    "movies",
    "tvshows",
    "music",
    "musicvideos",
    "books",
    "homevideos",
    "boxsets",
    "photos",
    "mixed",
];

/// Le type à dire à côté du nom d'une bibliothèque (la clé de `libraries.types`), ou `None`.
pub fn library_type_key(collection_type: Option<&str>) -> Option<&'static str> {
    let wanted = collection_type?.to_lowercase();
    NAMED_TYPES.into_iter().find(|named| *named == wanted)
}

pub fn is_music_library(collection_type: Option<&str>) -> bool {
    collection_type.is_some_and(|kind| kind.eq_ignore_ascii_case("music"))
}

pub fn music_libraries(libraries: &[NamedLibrary]) -> Vec<NamedLibrary> {
    libraries
        .iter()
        .filter(|library| is_music_library(library.collection_type.as_deref()))
        .cloned()
        .collect()
}

/// Ce que le compte voit des bibliothèques de musique (le même champ que « Bibliothèques »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicLibraryAccess {
    All,
    Some { count: usize, total: usize },
    None { total: usize },
}

fn flag(rights: &Value, key: &str) -> bool {
    rights[key] == Value::Bool(true)
}

pub fn music_library_access(rights: &Value, libraries: &[NamedLibrary]) -> MusicLibraryAccess {
    if flag(rights, "enableAllFolders") {
        return MusicLibraryAccess::All;
    }
    let enabled: Vec<&str> = rights["enabledFolders"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let count = libraries
        .iter()
        .filter(|library| enabled.contains(&library.id.as_str()))
        .count();
    let total = libraries.len();
    if count > 0 {
        MusicLibraryAccess::Some { count, total }
    } else {
        MusicLibraryAccess::None { total }
    }
}

fn part(key: &str) -> SummaryPart {
    SummaryPart {
        key: key.to_owned(),
        values: Vec::new(),
    }
}

/// L'état de la rubrique en une ligne (clés de `userRights`, sous `octave.summary`).
/// `access` : `None` tant que « Accès à Octave » n'est pas lu.
pub fn octave_summary(access: Option<bool>, rights: &Value, libraries: &[NamedLibrary]) -> Vec<SummaryPart> {
    if access == Some(false) {
        return vec![part("octave.summary.noAccess")];
    }
    let mut parts = Vec::new();
    if access == Some(true) {
        parts.push(part("octave.summary.access"));
    }
    if !flag(rights, "enableMediaPlayback") {
        parts.push(part("octave.summary.noPlayback"));
    }
    if libraries.is_empty() {
        parts.push(part("octave.summary.noMusicLibrary"));
    } else {
        parts.push(match music_library_access(rights, libraries) {
            MusicLibraryAccess::All => part("octave.summary.allMusic"),
            MusicLibraryAccess::Some { count, total } => SummaryPart {
                key: "octave.summary.someMusic".to_owned(),
                values: vec![
                    ("count".to_owned(), count.to_string()),
                    ("total".to_owned(), total.to_string()),
                ],
            },
            MusicLibraryAccess::None { .. } => part("octave.summary.noMusic"),
        });
    }
    if flag(rights, "enableContentDownloading") {
        parts.push(part("octave.summary.offline"));
    }
    parts
}

/// Bits/s → Mbit/s affichés (une décimale) ; 0 : sans limite.
pub fn bitrate_mbps(bits: f64) -> Option<f64> {
    (bits > 0.0).then(|| (bits / 100_000.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn library(id: &str, kind: Option<&str>) -> NamedLibrary {
        NamedLibrary {
            id: id.to_owned(),
            name: id.to_uppercase(),
            collection_type: kind.map(str::to_owned),
        }
    }

    fn keys(access: Option<bool>, rights: &Value, libraries: &[NamedLibrary]) -> Vec<String> {
        octave_summary(access, rights, libraries)
            .into_iter()
            .map(|part| part.key)
            .collect()
    }

    #[test]
    fn seules_les_bibliotheques_de_musique_comptent() {
        let all = [
            library("films", Some("movies")),
            library("zik", Some("Music")),
            library("mixte", None),
        ];
        let music = music_libraries(&all);
        assert_eq!(music.len(), 1);
        assert_eq!(music[0].id, "zik");
        assert_eq!(library_type_key(Some("TvShows")), Some("tvshows"));
        assert_eq!(library_type_key(Some("livetv")), None);
        assert_eq!(library_type_key(None), None);
    }

    #[test]
    fn sans_acces_la_rubrique_ne_dit_que_cela() {
        let rights = json!({ "enableAllFolders": true, "enableMediaPlayback": true });
        assert_eq!(
            keys(Some(false), &rights, &[library("zik", Some("music"))]),
            ["octave.summary.noAccess"]
        );
    }

    #[test]
    fn le_resume_dit_l_acces_la_musique_et_le_hors_ligne() {
        let music = [library("a", Some("music")), library("b", Some("music"))];
        let all = json!({ "enableAllFolders": true, "enableMediaPlayback": true, "enableContentDownloading": true });
        assert_eq!(
            keys(Some(true), &all, &music),
            [
                "octave.summary.access",
                "octave.summary.allMusic",
                "octave.summary.offline"
            ]
        );
        let some = json!({ "enableAllFolders": false, "enabledFolders": ["b", "films"], "enableMediaPlayback": false });
        let parts = octave_summary(None, &some, &music);
        assert_eq!(parts[0].key, "octave.summary.noPlayback");
        assert_eq!(parts[1].key, "octave.summary.someMusic");
        assert_eq!(
            parts[1].values,
            [
                ("count".to_owned(), "1".to_owned()),
                ("total".to_owned(), "2".to_owned())
            ]
        );
        let none = json!({ "enableAllFolders": false, "enabledFolders": ["films"], "enableMediaPlayback": true });
        assert_eq!(keys(Some(true), &none, &music)[1], "octave.summary.noMusic");
        assert_eq!(keys(Some(true), &all, &[])[1], "octave.summary.noMusicLibrary");
    }

    #[test]
    fn le_debit_se_dit_en_megabits() {
        assert_eq!(bitrate_mbps(0.0), None);
        assert_eq!(bitrate_mbps(8_000_000.0), Some(8.0));
        assert_eq!(bitrate_mbps(2_540_000.0), Some(2.5));
    }
}
