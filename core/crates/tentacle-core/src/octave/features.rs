//! Les FONCTIONS d'Octave : qui rend quoi, en direct ou par le serveur.
//!
//! La bibliothèque musicale, les playlists, les favoris, l'accueil et la
//! recherche sont rendus par le serveur Tentacle s'il déclare `music.library`,
//! et, en session DIRECTE seulement, par Jellyfin (`net/direct*.rs`) : avec un
//! serveur, Jellyfin n'est jamais un repli — c'est lui qui tient l'« Accès à
//! Octave » de chaque compte (`Supply::JellyfinDirect`).

use crate::capabilities::{Feature, Supply};

pub const FEATURES: &[Feature] = &[
    // Des règles du cœur, sur l'appareil : toujours.
    Feature::new("octave.queue", &[Supply::Local]),
    Feature::new("octave.resume", &[Supply::Local]),
    Feature::new("octave.mode", &[Supply::Local]),
    Feature::new("octave.deviceSearchHistory", &[Supply::Local]),
    // La bibliothèque : écouter, playlists, favoris, accueil, recherche (voir l'en-tête pour le direct).
    Feature::new(
        "octave.library",
        &[Supply::TentacleWith("music.library"), Supply::JellyfinDirect],
    ),
    Feature::new(
        "octave.playlists",
        &[Supply::TentacleWith("music.library"), Supply::JellyfinDirect],
    ),
    Feature::new(
        "octave.favorites",
        &[Supply::TentacleWith("music.library"), Supply::JellyfinDirect],
    ),
    Feature::new(
        "octave.search",
        &[Supply::TentacleWith("music.library"), Supply::JellyfinDirect],
    ),
    Feature::new(
        "octave.home",
        &[Supply::TentacleWith("music.library"), Supply::JellyfinDirect],
    ),
    // L'ordre des listes et les rubriques de la bibliothèque : en direct, les
    // favoris de Jellyfin et l'ordre gardé dans les préférences du compte
    // (`net/direct_lists.rs`) ; avec un serveur, lui seul s'il les déclare.
    Feature::new(
        "octave.listOrder",
        &[Supply::TentacleWith("music.listOrder"), Supply::JellyfinDirect],
    ),
    Feature::new(
        "octave.libraryFavorites",
        &[Supply::TentacleWith("music.libraryFavorites"), Supply::JellyfinDirect],
    ),
    // La musique gardée hors ligne : en direct, l'ORIGINAL de Jellyfin (`net/direct_offline.rs` pour le
    // plan, `offline/engine/` pour le transfert), droit `EnableContentDownloading` du compte vérifié.
    Feature::new(
        "octave.offline",
        &[Supply::TentacleWith("offline.music"), Supply::JellyfinDirect],
    ),
    // Ce que seul le serveur sait faire : rien à l'écran en direct (la description d'une playlist ne
    // s'écrit, dans Jellyfin, qu'avec la clé d'administration).
    Feature::new("octave.searchHistory", &[Supply::TentacleWith("music.searchHistory")]),
    // La lecture continue et Enrichir (M-17, M-18, vague 4M) : le serveur choisit les titres.
    Feature::new("octave.continuous", &[Supply::TentacleWith("music.suggestions")]),
    Feature::new("octave.enrich", &[Supply::TentacleWith("music.enrich")]),
    Feature::new("octave.addOnTop", &[Supply::TentacleWith("music.addOnTop")]),
    Feature::new("octave.newTracksPlace", &[Supply::TentacleWith("music.newTracksPlace")]),
    Feature::new("octave.playlistManage", &[Supply::TentacleWith("music.playlistManage")]),
    // Le lien public d'une playlist, et ses membres sur le même serveur : le serveur seul les tient.
    Feature::new("octave.playlistShare", &[Supply::TentacleWith("music.playlistShare")]),
    Feature::new(
        "octave.playlistMembers",
        &[Supply::TentacleWith("music.playlistMembers")],
    ),
    Feature::new("octave.sessions", &[Supply::TentacleWith("sessions.musicControl")]),
    Feature::new("octave.rights", &[Supply::TentacleWith("octave.rights")]),
    // L'import d'une playlist d'un autre service : le serveur lit la source et rapproche (lot import).
    Feature::new("octave.playlistImport", &[Supply::TentacleWith("music.playlistImport")]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::problems;

    #[test]
    fn the_music_is_jellyfin_s_in_direct_and_only_the_server_s_with_one() {
        use crate::capabilities::{Situation, provider_of};
        use crate::session::{Provider, SessionMode};
        let library = FEATURES.iter().find(|feature| feature.key == "octave.library").unwrap();
        let at = |mode, server_capabilities| {
            provider_of(
                library,
                &Situation {
                    mode,
                    server_capabilities,
                },
            )
        };
        assert_eq!(at(Some(SessionMode::Direct), &[]), Some(Provider::Jellyfin));
        assert_eq!(
            at(Some(SessionMode::Server), &["music.library"]),
            Some(Provider::Tentacle)
        );
        // Un serveur sans musique (d'avant, ou qui la refuse au compte) : jamais le relais de Jellyfin.
        assert_eq!(at(Some(SessionMode::Server), &[]), None);
        assert_eq!(at(None, &[]), None);
    }

    #[test]
    fn the_kept_music_is_jellyfin_s_in_direct() {
        use crate::capabilities::{Situation, provider_of};
        use crate::session::{Provider, SessionMode};
        let offline = FEATURES.iter().find(|feature| feature.key == "octave.offline").unwrap();
        let at = |mode, server_capabilities| {
            provider_of(
                offline,
                &Situation {
                    mode,
                    server_capabilities,
                },
            )
        };
        assert_eq!(at(Some(SessionMode::Direct), &[]), Some(Provider::Jellyfin));
        assert_eq!(
            at(Some(SessionMode::Server), &["offline.music"]),
            Some(Provider::Tentacle)
        );
        // Un serveur qui ne la déclare pas : rien, jamais Jellyfin derrière lui.
        assert_eq!(at(Some(SessionMode::Server), &[]), None);
    }

    #[test]
    fn the_declaration_is_well_formed() {
        let features: Vec<&Feature> = FEATURES.iter().collect();
        assert_eq!(problems(&features), Vec::<String>::new());
    }
}
