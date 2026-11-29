//! Sur la porte : le MOTEUR — l'ouvrir, le régler, garder un titre, les
//! gestes sur un transfert, les listes, et les rapports du pilote natif.
//!
//! Le cœur PLANIFIE et SURVEILLE ; le média reste tiré par le pilote natif
//! de la plateforme. Ce que le moteur lui demande part en évènements
//! (`OfflineEvent` : `transfer`, `signal`, `finalize`…) ; ce qu'il en apprend
//! revient par les intentions `driver…` et `finalized`. Le traitement :
//! `engine_handle.rs`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::engine_types::{
    OfflineDriverOutcome, OfflineEngineLimits, OfflineEngineStatus, OfflineFinalizeVerdict, OfflineRemoveOutcome,
};
use crate::offline::engine::enqueue::{OfflineEnqueueItemInput, OfflineEnqueueOutcome};
use crate::offline::engine::listing::OfflineListEntry;
use crate::offline::engine::usage::OfflineUsageRepair;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum OfflineEngineIntent {
    /// Ouvre le moteur sur la base locale (`tentacle-local.db`, telle que
    /// l'appareil l'a déjà) et le dossier des médias, puis le démarre au nom
    /// du compte de l'appareil : la session du cœur — pendant un profil, le
    /// compte mis de côté. Sans session : `no_session`. ⚠️ Tant que le cœur
    /// tient cette base, l'hôte ne l'ouvre plus lui-même.
    #[serde(rename = "engineOpen", rename_all = "camelCase")]
    EngineOpen {
        db_path: String,
        media_root: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limits: Option<OfflineEngineLimits>,
    },
    /// Ferme le moteur et rend la base (changement de dossier des médias).
    #[serde(rename = "engineClose")]
    EngineClose,
    /// Ce que la plateforme règle a changé : la file est relue.
    #[serde(rename = "engineLimits")]
    EngineLimits { limits: OfflineEngineLimits },
    /// La session a changé (connexion, autre compte, jeton renouvelé) : le
    /// fournisseur du moteur est recalculé maintenant.
    #[serde(rename = "engineRefreshProvider")]
    EngineRefreshProvider,
    #[serde(rename = "engineStatus")]
    EngineStatus,
    /// Retour au premier plan : les relances échues pendant que le système
    /// gelait les minuteries repartent.
    #[serde(rename = "sweepRetries")]
    SweepRetries,
    /// Met un lot en file, ou le refuse EN BLOC faute de place. `freeBytes` :
    /// l'espace libre du disque, mesuré par le client.
    #[serde(rename = "enqueue", rename_all = "camelCase")]
    Enqueue {
        items: Vec<OfflineEnqueueItemInput>,
        free_bytes: i64,
        /// La réserve laissée libre (2 Gio par défaut, moins sur un téléphone).
        #[serde(default)]
        #[ts(optional = nullable)]
        margin_bytes: Option<i64>,
    },
    /// Pause EXPLICITE : elle ne se relève qu'au geste.
    #[serde(rename = "pause", rename_all = "camelCase")]
    Pause { file_id: i64 },
    #[serde(rename = "resume", rename_all = "camelCase")]
    Resume { file_id: i64 },
    #[serde(rename = "cancel", rename_all = "camelCase")]
    Cancel { file_id: i64 },
    /// Retire un titre gardé pour ce compte ; le fichier part avec le dernier
    /// compte qui le gardait. Un transfert en vol est d'abord annulé, et le
    /// pilote attendu (5 s au plus : au-delà, `offline_transfer_running`).
    #[serde(rename = "remove", rename_all = "camelCase")]
    Remove { file_id: i64 },
    /// Pause SYSTÈME de tout ce qui tourne ou attend (réseau cellulaire quand
    /// seul le Wi-Fi est autorisé).
    #[serde(rename = "suspendForSystem")]
    SuspendForSystem,
    /// Les conditions reviennent : les pauses système repartent, pas les explicites.
    #[serde(rename = "resumeSystemPauses")]
    ResumeSystemPauses,
    /// Les titres gardés par le compte de l'appareil, transferts compris.
    #[serde(rename = "list")]
    List,
    /// L'état d'un titre pour ce compte (le badge de la fiche).
    #[serde(rename = "stateForItem", rename_all = "camelCase")]
    StateForItem { item_id: String },
    /// « Supprimer après visionnage », par compte.
    #[serde(rename = "setAutoDelete", rename_all = "camelCase")]
    SetAutoDelete {
        file_id: i64,
        enabled: bool,
        #[serde(default)]
        #[ts(optional = nullable)]
        delay_minutes: Option<i64>,
    },
    /// Octets occupés par tous les fichiers, partiels compris.
    #[serde(rename = "diskUsage")]
    DiskUsage,
    /// Recale la base sur le disque ; `removeOrphans` : efface aussi ce qui
    /// n'a plus de propriétaire.
    #[serde(rename = "repairUsage", rename_all = "camelCase")]
    RepairUsage {
        #[serde(default)]
        #[ts(optional = nullable)]
        remove_orphans: Option<bool>,
    },
    /// Le pilote a écrit : `bytes` est le total cumulé du fichier qu'il tire.
    #[serde(rename = "driverBytes", rename_all = "camelCase")]
    DriverBytes { file_id: i64, bytes: i64 },
    /// Le pilote annonce le total attendu (affichage seulement).
    #[serde(rename = "driverTotal", rename_all = "camelCase")]
    DriverTotal { file_id: i64, total_bytes: i64 },
    /// Les en-têtes de la réponse : son statut, et la session de transcodage
    /// que le serveur a choisie.
    #[serde(rename = "driverHeaders", rename_all = "camelCase")]
    DriverHeaders {
        file_id: i64,
        status: i64,
        #[serde(default)]
        #[ts(optional = nullable)]
        play_session: Option<String>,
        #[serde(default)]
        #[ts(optional = nullable)]
        device_id: Option<String>,
    },
    /// Le pilote s'est arrêté.
    #[serde(rename = "driverOutcome", rename_all = "camelCase")]
    DriverOutcome {
        file_id: i64,
        outcome: OfflineDriverOutcome,
    },
    /// La plateforme a finalisé (ou non) le fichier Allégé.
    #[serde(rename = "finalized", rename_all = "camelCase")]
    Finalized {
        file_id: i64,
        verdict: OfflineFinalizeVerdict,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum OfflineEngineAnswer {
    #[serde(rename = "engineOpen")]
    EngineOpen(OfflineEngineStatus),
    #[serde(rename = "engineClose")]
    EngineClose(()),
    #[serde(rename = "engineLimits")]
    EngineLimits(OfflineEngineStatus),
    #[serde(rename = "engineRefreshProvider")]
    EngineRefreshProvider(OfflineEngineStatus),
    #[serde(rename = "engineStatus")]
    EngineStatus(OfflineEngineStatus),
    #[serde(rename = "sweepRetries")]
    SweepRetries(()),
    #[serde(rename = "enqueue")]
    Enqueue(OfflineEnqueueOutcome),
    #[serde(rename = "pause")]
    Pause(()),
    #[serde(rename = "resume")]
    Resume(()),
    #[serde(rename = "cancel")]
    Cancel(()),
    #[serde(rename = "remove")]
    Remove(OfflineRemoveOutcome),
    #[serde(rename = "suspendForSystem")]
    SuspendForSystem(()),
    #[serde(rename = "resumeSystemPauses")]
    ResumeSystemPauses(()),
    #[serde(rename = "list")]
    List(Vec<OfflineListEntry>),
    #[serde(rename = "stateForItem")]
    StateForItem(Option<Box<OfflineListEntry>>),
    #[serde(rename = "setAutoDelete")]
    SetAutoDelete(()),
    #[serde(rename = "diskUsage")]
    DiskUsage(i64),
    #[serde(rename = "repairUsage")]
    RepairUsage(OfflineUsageRepair),
    #[serde(rename = "driverBytes")]
    DriverBytes(()),
    #[serde(rename = "driverTotal")]
    DriverTotal(()),
    #[serde(rename = "driverHeaders")]
    DriverHeaders(()),
    #[serde(rename = "driverOutcome")]
    DriverOutcome(()),
    #[serde(rename = "finalized")]
    Finalized(()),
}
