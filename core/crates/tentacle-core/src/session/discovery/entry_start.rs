//! OÙ MÈNE LA DÉCONNEXION — et l'ouverture sans session (H-13). La règle : on revient à la
//! connexion du serveur qu'on vient de QUITTER. Une session Tentacle refermée rouvre la connexion de
//! CE serveur Tentacle (son compte, sa connexion rapide), jamais le dernier Jellyfin direct de
//! l'appareil ; une session directe refermée rouvre « Qui regarde ? » ou la connexion de son Jellyfin.
//! Sans mémoire (un appareil d'avant la règle) : l'ordre d'avant — « Qui regarde ? », le compte
//! direct à reconnecter, le serveur Tentacle réglé, puis le champ unique.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::session::SessionMode;

/// Le premier écran de la connexion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ConnectEntryStart")]
pub enum EntryStart {
    /// « Qui regarde ? » : plusieurs comptes directs sur l'appareil.
    Picker,
    /// La connexion du serveur Tentacle réglé.
    Server { server_url: String },
    /// La connexion directe de ce Jellyfin, sur l'adresse exacte du dernier compte employé ; son nom et sa version, si
    /// l'appareil les sait.
    Direct {
        server_url: String,
        name: Option<String>,
        version: Option<String>,
    },
    /// Le champ « votre serveur ».
    Choose,
}

/// Un Jellyfin que l'appareil a retenu.
#[derive(Clone, Debug, Default)]
pub struct KnownJellyfin {
    pub url: String,
    pub name: Option<String>,
    pub version: Option<String>,
}

/// Ce que l'appareil sait au moment d'ouvrir la connexion.
pub struct EntryFacts {
    pub direct_offered: bool,
    /// « Qui regarde ? » se pose (direct).
    pub picker: bool,
    /// Le serveur Tentacle réglé.
    pub server_url: Option<String>,
    /// Le Jellyfin du compte direct à reconnecter (plus aucun compte connecté).
    pub reconnect: Option<KnownJellyfin>,
    /// La dernière session ouverte sur l'appareil.
    pub last_mode: Option<SessionMode>,
}

pub fn entry_start(facts: EntryFacts) -> EntryStart {
    let server = facts.server_url.map(|server_url| EntryStart::Server { server_url });
    // Après une session Tentacle : sa connexion — ou, le serveur oublié (« Changer de serveur »,
    // « Oublier aussi ce serveur »), le champ « votre serveur ».
    if facts.last_mode == Some(SessionMode::Server) {
        return server.unwrap_or(EntryStart::Choose);
    }
    if facts.direct_offered && facts.picker {
        return EntryStart::Picker;
    }
    let direct = facts
        .reconnect
        .filter(|_| facts.direct_offered)
        .map(|known| EntryStart::Direct {
            server_url: known.url,
            name: known.name,
            version: known.version,
        });
    direct.or(server).unwrap_or(EntryStart::Choose)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TENTACLE: &str = "https://tentacle.maison";
    const JELLYFIN: &str = "https://maison.fr/jellyfin";

    fn facts(last_mode: Option<SessionMode>) -> EntryFacts {
        EntryFacts {
            direct_offered: true,
            picker: false,
            server_url: Some(TENTACLE.to_owned()),
            reconnect: Some(KnownJellyfin {
                url: JELLYFIN.to_owned(),
                name: Some("Maison".to_owned()),
                version: None,
            }),
            last_mode,
        }
    }

    #[test]
    fn leaving_a_tentacle_server_reopens_its_sign_in_never_the_last_direct_jellyfin() {
        let server = EntryStart::Server {
            server_url: TENTACLE.to_owned(),
        };
        assert_eq!(entry_start(facts(Some(SessionMode::Server))), server);
        // Même avec « Qui regarde ? » qui se poserait en direct.
        assert_eq!(
            entry_start(EntryFacts {
                picker: true,
                ..facts(Some(SessionMode::Server))
            }),
            server
        );
    }

    #[test]
    fn leaving_a_direct_session_reopens_its_jellyfin_or_the_picker() {
        let direct = EntryStart::Direct {
            server_url: JELLYFIN.to_owned(),
            name: Some("Maison".to_owned()),
            version: None,
        };
        assert_eq!(entry_start(facts(Some(SessionMode::Direct))), direct);
        assert_eq!(
            entry_start(EntryFacts {
                picker: true,
                ..facts(Some(SessionMode::Direct))
            }),
            EntryStart::Picker
        );
        // Sans mémoire : l'ordre d'avant.
        assert_eq!(entry_start(facts(None)), direct);
    }

    #[test]
    fn without_the_direct_only_the_tentacle_server_or_the_field() {
        let off = |last_mode| EntryFacts {
            direct_offered: false,
            picker: true,
            ..facts(last_mode)
        };
        for last_mode in [None, Some(SessionMode::Direct), Some(SessionMode::Server)] {
            assert_eq!(
                entry_start(off(last_mode)),
                EntryStart::Server {
                    server_url: TENTACLE.to_owned()
                }
            );
        }
        assert_eq!(
            entry_start(EntryFacts {
                server_url: None,
                ..off(Some(SessionMode::Direct))
            }),
            EntryStart::Choose
        );
    }

    #[test]
    fn a_forgotten_tentacle_server_leads_to_the_field_never_to_a_direct_jellyfin() {
        let forgotten = EntryFacts {
            server_url: None,
            picker: true,
            ..facts(Some(SessionMode::Server))
        };
        assert_eq!(entry_start(forgotten), EntryStart::Choose);
    }
}
