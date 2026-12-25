//! CE QUE LE LECTEUR PEUT LIRE d'un titre (M-5, vague 4M) — une série, une saison, une collection
//! n'ont pas de flux : ouvrir le lecteur dessus finissait en échec de lecture, sans rien dire de
//! juste (« aucun flux compatible »).
//!
//! Le chemin fautif : le geste « lire ce titre » d'une page d'extension (`ViewTitleAct::Play`) est
//! résolu par sa clé TMDB, et pour une série c'est la SÉRIE que le serveur rend — la fiche du cœur,
//! elle, demande d'abord au moteur quel épisode lire. Un lien, une notification peuvent faire de
//! même. Plutôt que de corriger chaque appelant, le lecteur regarde ce qu'on lui tend :
//! - un titre LISIBLE (film, épisode, vidéo, bande-annonce…) : il se lit ;
//! - une SÉRIE : l'épisode à lire est demandé au moteur (l'entamé, sinon le premier non vu — la
//!   règle du bouton « Lire » d'une série) et le lecteur s'y rend ; sans épisode à lire, sa fiche ;
//! - tout autre CONTENEUR (saison, collection, dossier, playlist) : sa fiche.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Ce qu'un titre est pour le lecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WatchKind {
    /// Il a un flux : il se lit.
    Playable,
    /// Une série : son épisode à lire est à demander.
    Series,
    /// Un conteneur sans flux à lui : sa fiche.
    Container,
}

/// Lit le genre d'un titre TEL QUE JELLYFIN LE REND (`Type`, `IsFolder`). Un titre sans genre connu
/// est tenu pour lisible : la négociation dira le reste, comme avant.
pub fn watch_kind(item: &Value) -> WatchKind {
    match item.get("Type").and_then(Value::as_str) {
        Some("Series") => WatchKind::Series,
        Some("Season" | "BoxSet" | "Folder" | "CollectionFolder" | "UserView" | "Playlist" | "MusicAlbum") => {
            WatchKind::Container
        }
        _ if item.get("IsFolder").and_then(Value::as_bool) == Some(true) => WatchKind::Container,
        _ => WatchKind::Playable,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_film_or_an_episode_plays_and_a_series_asks_for_its_episode() {
        assert_eq!(watch_kind(&json!({ "Type": "Movie" })), WatchKind::Playable);
        assert_eq!(
            watch_kind(&json!({ "Type": "Episode", "IsFolder": false })),
            WatchKind::Playable
        );
        assert_eq!(watch_kind(&json!({ "Type": "Video" })), WatchKind::Playable);
        assert_eq!(
            watch_kind(&json!({ "Type": "Series", "IsFolder": true })),
            WatchKind::Series
        );
    }

    #[test]
    fn a_container_without_a_stream_goes_to_its_page() {
        for kind in ["Season", "BoxSet", "Folder", "CollectionFolder", "Playlist"] {
            assert_eq!(watch_kind(&json!({ "Type": kind })), WatchKind::Container, "{kind}");
        }
        // Un genre inconnu, mais un dossier : rien à lire.
        assert_eq!(
            watch_kind(&json!({ "Type": "PhotoAlbum", "IsFolder": true })),
            WatchKind::Container
        );
    }

    #[test]
    fn an_unknown_title_is_left_to_the_negotiation() {
        assert_eq!(watch_kind(&json!({})), WatchKind::Playable);
        assert_eq!(watch_kind(&json!({ "Type": "Trailer" })), WatchKind::Playable);
        assert_eq!(watch_kind(&Value::Null), WatchKind::Playable);
    }
}
