//! Ce qu'Octave OFFRE à cet instant — ses destinations, ses pages, ses écritures. En ligne : tout. Hors
//! ligne (vague 4J, J-7) : la COPIE d'Octave limitée à ce que l'appareil garde — l'accueil, la recherche
//! (dans ce qui est gardé), les playlists, une playlist ou un album gardés, « Sur cet appareil », les
//! réglages ; ni la bibliothèque, ni les titres likés, ni un artiste, un mix, une ambiance, une playlist de
//! l'extension (pas de catalogue, pas de recommandation) ; et rien qui écrive (créer, importer).
//!
//! L'écran ne décide rien : il montre ce que la règle offre, et une page qu'elle n'offre pas mène à
//! l'accueil (l'adresse est remplacée, comme `<Navigate replace />`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les destinations du rail, dans leur ordre.
const DESTINATIONS: [&str; 5] = ["home", "search", "library", "liked", "playlists"];
const OFFLINE_DESTINATIONS: [&str; 3] = ["home", "search", "playlists"];
/// Les pages qu'Octave sert hors ligne (le reste mène à l'accueil).
const OFFLINE_PAGES: [&str; 7] = ["home", "search", "playlists", "playlist", "album", "device", "settings"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModeScopeTold {
    /// Octave est hors ligne (la musique gardée répond).
    pub offline: bool,
    /// Les destinations du rail : `home`, `search`, `library`, `liked`, `playlists`.
    pub destinations: Vec<String>,
    /// Les pages servies ; `null` : toutes.
    pub pages: Option<Vec<String>>,
    /// Les gestes qui écrivent (créer une playlist, importer) sont offerts.
    pub writes: bool,
}

pub fn octave_scope(offline: bool) -> ModeScopeTold {
    let owned = |list: &[&str]| list.iter().map(|item| (*item).to_owned()).collect::<Vec<_>>();
    if offline {
        ModeScopeTold {
            offline,
            destinations: owned(&OFFLINE_DESTINATIONS),
            pages: Some(owned(&OFFLINE_PAGES)),
            writes: false,
        }
    } else {
        ModeScopeTold {
            offline,
            destinations: owned(&DESTINATIONS),
            pages: None,
            writes: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::octave_scope;

    #[test]
    fn en_ligne_tout_hors_ligne_ce_qui_est_garde() {
        let online = octave_scope(false);
        assert_eq!(online.destinations.len(), 5);
        assert!(online.pages.is_none() && online.writes);
        let offline = octave_scope(true);
        assert_eq!(offline.destinations, ["home", "search", "playlists"]);
        let pages = offline.pages.expect("des pages");
        assert!(pages.iter().any(|page| page == "playlist") && !pages.iter().any(|page| page == "library"));
        assert!(
            !pages
                .iter()
                .any(|page| page == "liked" || page == "artist" || page == "mood")
        );
        assert!(!offline.writes, "rien ne s'écrit sans réseau");
    }
}
