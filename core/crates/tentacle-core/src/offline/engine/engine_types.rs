//! Ce que l'orchestrateur reçoit de la plateforme (`Provider`,
//! `EngineLimits`) et ce qu'il lui rend (`EngineOutput`).

use super::paths::CAPACITY_MARGIN_BYTES;
use super::provider::{ServerCreds, ServerPrepare};
use super::retry::RETRY_DELAYS_MS;
use super::rows::OfflineVariant;
use super::transfer::{DriverRequest, HostCall, TransferFlags};
use crate::offline::direct::provider::DirectCreds;
use crate::offline::rules::retry::OfflineHoldState;

/// Un seul transfert à la fois : deux se disputaient la bande passante, le
/// disque et le processeur de la finalisation. La plateforme peut en
/// demander plus le temps d'une suspension système (`EngineLimits::parallel`).
pub const MAX_PARALLEL: i64 = 1;

/// Garde-fou : au-delà, on sature la connexion sans rien terminer plus vite.
pub(super) const PARALLEL_CEILING: i64 = 4;

/// D'où vient le média.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provider {
    /// Le serveur Tentacle ; `prepare` : il sait préparer l'Allégé lui-même
    /// (capacité `offline.serverPrepare`).
    Tentacle {
        creds: ServerCreds,
        prepare: Option<ServerPrepare>,
    },
    /// Jellyfin en direct, avec le jeton de l'utilisateur.
    Jellyfin(DirectCreds),
}

/// Ce que la plateforme règle, relu à chaque `pump`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineLimits {
    /// Combien de transferts ensemble, maintenant (`MAX_PARALLEL` par défaut).
    pub parallel: i64,
    /// Places des titres de musique au-delà de `parallel` ; 0 : aucune.
    pub music_parallel: i64,
    /// Les transferts peuvent-ils PARTIR (réseau autorisé) ? `None` : toujours.
    pub can_transfer: Option<bool>,
    /// Combien de relances d'une coupure repartent SANS délai (iPhone derrière).
    pub immediate_network_retries: i64,
    /// Échelle des relances après une erreur réparable ; vide : aucune.
    pub retry_delays_ms: Vec<i64>,
    /// La plateforme finalise-t-elle l'Allégé (remux du MP4 fragmenté) ?
    pub finalizes_light: bool,
    /// La réserve qu'un lot laisse libre sur le disque.
    pub margin_bytes: i64,
    /// Le moteur tire-t-il lui-même les médias, par l'hôte (`runtime/pilot.rs`) ?
    pub pulls: bool,
    /// Ce qui part peut-il passer par les données mobiles ? Chaque demande le porte.
    pub cellular: bool,
}

impl Default for EngineLimits {
    fn default() -> Self {
        Self {
            parallel: MAX_PARALLEL,
            music_parallel: 0,
            can_transfer: None,
            immediate_network_retries: 0,
            retry_delays_ms: RETRY_DELAYS_MS.to_vec(),
            finalizes_light: false,
            margin_bytes: CAPACITY_MARGIN_BYTES,
            pulls: false,
            cellular: true,
        }
    }
}

/// Ce que l'hôte doit faire après un geste ou un rapport.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineOutput {
    /// À remettre au pilote natif.
    Transfer { file_id: i64, request: DriverRequest },
    /// Les bascules d'un transfert en vol ont changé : le pilote doit s'arrêter.
    Signal { file_id: i64, flags: TransferFlags },
    /// La règle des données mobiles d'un transfert en vol a changé : le pilote le remet au système avec la nouvelle.
    Cellular { file_id: i64, allowed: bool },
    /// Un appel au mieux, sans réponse attendue (`DELETE`).
    Call(HostCall),
    /// Demander la liste des segments d'un allégé pris en direct.
    Playlist {
        file_id: i64,
        url: String,
        headers: Vec<(String, String)>,
    },
    /// Refaire l'index du fichier Allégé fragmenté, sans réencoder : `path` vers `remuxed`, puis le dire
    /// (`on_finalized`). L'original reste, c'est le moteur qui remplace.
    Finalize {
        file_id: i64,
        path: String,
        remuxed: String,
        variant: OfflineVariant,
        rel_path: String,
    },
    /// `downloads://progress`.
    Progress {
        file_id: i64,
        bytes_done: i64,
        expected_size: Option<i64>,
    },
    /// `downloads://changed` : l'interface relit ses listes.
    Changed,
    /// Bascule « au moins un transfert en cours », aux seules transitions.
    Busy(bool),
    /// Ce qui tient la plateforme au-delà des transferts en vol.
    Held(OfflineHoldState),
    /// Une défaillance qu'aucun chemin prévu n'explique : à tracer.
    Unexpected(&'static str),
}

/// La tête de file peut-elle partir à côté de ce qui tourne ? Un film à la
/// fois, mais PLUSIEURS titres de musique quand la plateforme le demande :
/// leur temps part dans la préparation du serveur, pas dans la bande
/// passante. Jamais un film à côté d'un titre, ni l'inverse (`musicLane.ts`).
pub fn may_start(next_is_music: bool, active_total: i64, active_music: i64, all: i64, music: i64) -> bool {
    if next_is_music && music > all {
        return active_total == active_music && active_music < music;
    }
    active_total < all
}
