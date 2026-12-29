//! Ce que le hors ligne DIT de lui-même : ce que le moteur demande à l'hôte
//! (remettre un transfert au pilote natif, l'arrêter, finaliser un fichier)
//! et ce qu'il annonce à l'interface (progression, listes à relire, activité).
//!
//! C'est `EngineOutput`, tel qu'il traverse la porte. Deux sorties du moteur
//! n'y sont PAS : l'appel au mieux (`Call`) et la liste des segments
//! (`Playlist`) — le cœur les fait lui-même, par le réseau du socle
//! (`runtime/net.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::engine::engine_types::EngineOutput;
use super::engine::rows::OfflineVariant;
use super::engine::transfer::DriverRequest;
use super::rules::retry::OfflineHoldState;
use super::shelf::follow::{OfflineFollowCard, OfflineNotice};

/// La demande remise au pilote natif — le `TransferRequest` d'aujourd'hui.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineTransferRequest {
    pub url: String,
    /// ⚠️ Portent le JETON : jamais journalisés, jamais écrits sur le disque.
    /// Jamais `Range` : c'est le pilote qui pose la demande de plage.
    pub headers: BTreeMap<String, String>,
    /// Chemin du `.part`, tel que le volume des médias le nomme.
    pub part_path: String,
    /// `> 0` : reprendre à cet octet.
    pub resume_from: i64,
    /// Oublier tout état de reprise attaché à ce `.part` (jeton de reprise d'iOS).
    pub forget_resume_state: bool,
    /// « Wi-Fi seulement » : `false`, le système n'emmène jamais cette tâche sur les données mobiles, app endormie
    /// comprise.
    pub cellular: bool,
}

impl From<DriverRequest> for OfflineTransferRequest {
    fn from(request: DriverRequest) -> Self {
        Self {
            url: request.url,
            headers: request.headers.into_iter().collect(),
            part_path: request.part_path,
            resume_from: request.resume_from,
            forget_resume_state: request.forget_resume_state,
            cellular: request.cellular,
        }
    }
}

/// Les bascules d'un transfert en vol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineTransferFlags {
    pub pause: bool,
    pub cancel: bool,
}

/// Ce que ce domaine dit de lui-même, sans qu'on le lui demande.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineEvent {
    /// À remettre au pilote natif ; ses rapports reviennent par `driverBytes`,
    /// `driverTotal`, `driverHeaders` puis `driverOutcome`.
    #[serde(rename_all = "camelCase")]
    Transfer {
        file_id: i64,
        request: OfflineTransferRequest,
    },
    /// Les bascules d'un transfert en vol ont changé : le pilote s'arrête, et
    /// le dit (`driverOutcome`).
    #[serde(rename_all = "camelCase")]
    Signal { file_id: i64, flags: OfflineTransferFlags },
    /// La règle des données mobiles a changé : le pilote remet la tâche en vol au système, avec ce qu'elle a reçu.
    #[serde(rename_all = "camelCase")]
    Cellular { file_id: i64, allowed: bool },
    /// Un fichier Allégé fragmenté est arrivé, sans l'index qu'un lecteur demande pour s'y déplacer : le remux natif,
    /// sans réencoder, de `path` vers `remuxed`, puis `finalized`. L'original reste : c'est le moteur qui juge et
    /// remplace.
    #[serde(rename_all = "camelCase")]
    Finalize {
        file_id: i64,
        path: String,
        remuxed: String,
        variant: OfflineVariant,
        rel_path: String,
    },
    /// `downloads://progress`.
    #[serde(rename_all = "camelCase")]
    Progress {
        file_id: i64,
        bytes_done: i64,
        expected_size: Option<i64>,
    },
    /// `downloads://changed` : l'interface relit ses listes.
    Changed,
    /// La progression LOCALE a changé (position, vu) : listes et états se
    /// relisent — jamais la source du lecteur, qui rechargerait le média.
    PlaybackChanged,
    /// « Au moins un transfert en cours », aux seules transitions.
    Busy { busy: bool },
    /// Ce qui tient la plateforme au-delà des transferts en vol. `keepsApp` : le verdict, l'app reste en vie écran
    /// éteint (le service de premier plan d'Android).
    #[serde(rename_all = "camelCase")]
    Held {
        #[serde(flatten)]
        #[ts(flatten)]
        state: OfflineHoldState,
        keeps_app: bool,
    },
    /// Le suivi du lot à montrer hors de l'app, tel quel (Live Activity, notification) ; `null` : il s'efface. Le
    /// natif rend le sort de ce dessin (`offline.liveFate`, avec son numéro).
    ///
    /// `held` : l'app est tenue en vie ; Android le montre sur la notification de son service, sinon seul.
    Live {
        drawing: i64,
        held: bool,
        card: Option<Box<OfflineFollowCard>>,
    },
    /// Jellyfin vient de rendre le compte ENTIER : l'absence de photo qu'il dit est un constat, plus un doute.
    AccountConfirmed,
    /// Une annonce à poser dans le centre du téléphone.
    Notice { notice: OfflineNotice },
    /// Une défaillance qu'aucun chemin prévu n'explique — à tracer par
    /// l'hôte ; `context` est un nom de code (`transfer.download`), jamais
    /// un message.
    Unexpected { context: String },
}

impl OfflineEvent {
    /// Ce que cette sortie du moteur dit à l'hôte ; `None` pour ce que le
    /// cœur fait lui-même (`Call`, `Playlist`).
    pub fn from_output(output: EngineOutput) -> Option<Self> {
        Some(match output {
            EngineOutput::Transfer { file_id, request } => Self::Transfer {
                file_id,
                request: request.into(),
            },
            EngineOutput::Signal { file_id, flags } => Self::Signal {
                file_id,
                flags: OfflineTransferFlags {
                    pause: flags.pause,
                    cancel: flags.cancel,
                },
            },
            EngineOutput::Cellular { file_id, allowed } => Self::Cellular { file_id, allowed },
            EngineOutput::Finalize {
                file_id,
                path,
                remuxed,
                variant,
                rel_path,
            } => Self::Finalize {
                file_id,
                path,
                remuxed,
                variant,
                rel_path,
            },
            EngineOutput::Progress {
                file_id,
                bytes_done,
                expected_size,
            } => Self::Progress {
                file_id,
                bytes_done,
                expected_size,
            },
            EngineOutput::Changed => Self::Changed,
            EngineOutput::Busy(busy) => Self::Busy { busy },
            EngineOutput::Held(state) => Self::Held {
                state,
                keeps_app: state.keeps_app(),
            },
            EngineOutput::Unexpected(context) => Self::Unexpected {
                context: context.to_owned(),
            },
            EngineOutput::Call(_) | EngineOutput::Playlist { .. } => return None,
        })
    }
}
