//! Ce que le sujet « moteur » reçoit et rend sur la porte : les réglages de
//! la plateforme, les rapports du pilote natif, l'état du moteur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::end::FinalizeVerdict;
use crate::offline::engine::engine_types::{EngineLimits, Provider};
use crate::offline::engine::opening::OpenReport;
use crate::offline::engine::transfer::DriverFailure;
use crate::offline::rules::retry::OfflineHoldState;
use crate::offline::state::{OfflineOpened, OfflineOwnership};

/// Ce que la plateforme règle — l'état que le moteur relit à chaque relance
/// de la file. C'est ce que `parallelLimit`, `canTransfer`,
/// `immediateNetworkRetries` et `finalizeMedia` disaient par des fonctions.
/// Un champ absent prend sa valeur par défaut : chaque envoi dit TOUT.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineEngineLimits {
    /// Combien de transferts ensemble, maintenant (1 par défaut, 4 au plus).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub parallel: Option<i64>,
    /// Places des titres de musique au-delà de `parallel` (aucune par défaut).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub music_parallel: Option<i64>,
    /// Les transferts peuvent-ils PARTIR (réseau autorisé, serveur joignable) ?
    /// Absent : toujours.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub can_transfer: Option<bool>,
    /// Combien de relances d'une coupure repartent SANS délai (iPhone derrière).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub immediate_network_retries: Option<i64>,
    /// Échelle des relances après une erreur réparable ; vide : aucune.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub retry_delays_ms: Option<Vec<i64>>,
    /// La plateforme finalise-t-elle l'Allégé (remux du MP4 fragmenté) ? Si
    /// oui, elle reçoit `finalize` et répond `finalized`.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub finalizes_light: Option<bool>,
    /// La réserve qu'un lot laisse libre sur le disque (2 Gio par défaut, moins sur un téléphone).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub margin_bytes: Option<i64>,
    /// Le moteur tire lui-même les médias, si l'hôte sait le faire ; sinon il les demande (`transfer`). Lu à
    /// l'ouverture.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub pulls: Option<bool>,
}

impl From<OfflineEngineLimits> for EngineLimits {
    fn from(limits: OfflineEngineLimits) -> Self {
        let defaults = Self::default();
        Self {
            parallel: limits.parallel.unwrap_or(defaults.parallel),
            music_parallel: limits.music_parallel.unwrap_or(defaults.music_parallel),
            can_transfer: limits.can_transfer,
            immediate_network_retries: limits
                .immediate_network_retries
                .unwrap_or(defaults.immediate_network_retries),
            retry_delays_ms: limits.retry_delays_ms.unwrap_or(defaults.retry_delays_ms),
            finalizes_light: limits.finalizes_light.unwrap_or(defaults.finalizes_light),
            margin_bytes: limits.margin_bytes.unwrap_or(defaults.margin_bytes),
            pulls: limits.pulls.unwrap_or(defaults.pulls),
            // Seul un appareil qu'on emporte a cette règle, et il la dit par ses réglages (`runtime/device.rs`).
            cellular: defaults.cellular,
        }
    }
}

/// Pourquoi le pilote natif a échoué — les causes de `TransferOutcome`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum OfflineDriverFailure {
    Network,
    DiskFull,
    Io,
    /// Un 200 alors qu'une reprise était demandée, et le pilote n'a pas pu tronquer.
    RangeIgnored,
}

/// Comment le pilote natif s'est arrêté — le `TransferOutcome` d'aujourd'hui,
/// plus `threw` (le pilote a levé : coupé net par un geste, ou défaut).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineDriverOutcome {
    /// La réponse est allée au bout ; `retryAfter` : son en-tête `Retry-After`.
    #[serde(rename_all = "camelCase")]
    Done {
        status: i64,
        #[serde(default)]
        #[ts(optional = nullable)]
        retry_after: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Paused {
        bytes_known: i64,
    },
    Canceled,
    #[serde(rename_all = "camelCase")]
    Failed {
        cause: OfflineDriverFailure,
        bytes_known: i64,
    },
    Threw,
}

impl From<OfflineDriverOutcome> for HostOutcome {
    fn from(outcome: OfflineDriverOutcome) -> Self {
        match outcome {
            OfflineDriverOutcome::Done { status, retry_after } => Self::Done { status, retry_after },
            OfflineDriverOutcome::Paused { bytes_known } => Self::Paused { bytes_known },
            OfflineDriverOutcome::Canceled => Self::Canceled,
            OfflineDriverOutcome::Failed { cause, bytes_known } => Self::Failed {
                cause: match cause {
                    OfflineDriverFailure::Network => DriverFailure::Network,
                    OfflineDriverFailure::DiskFull => DriverFailure::DiskFull,
                    OfflineDriverFailure::Io => DriverFailure::Io,
                    OfflineDriverFailure::RangeIgnored => DriverFailure::RangeIgnored,
                },
                bytes_known,
            },
            OfflineDriverOutcome::Threw => Self::Threw,
        }
    }
}

/// Ce que la plateforme rend d'une finalisation (remux du MP4 fragmenté).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineFinalizeVerdict {
    Ok,
    /// Le média est arrivé SANS son index : aucun remux ne le sauvera.
    Unusable,
    /// Le remux a produit une image SANS SON : retenter donnerait le même fichier.
    NoAudio,
    /// La finalisation a échoué : elle sera retentée seule.
    Failed,
}

impl From<OfflineFinalizeVerdict> for FinalizeVerdict {
    fn from(verdict: OfflineFinalizeVerdict) -> Self {
        match verdict {
            OfflineFinalizeVerdict::Ok => Self::Ok,
            OfflineFinalizeVerdict::Unusable => Self::Unusable,
            OfflineFinalizeVerdict::NoAudio => Self::NoAudio,
            OfflineFinalizeVerdict::Failed => Self::Failed,
        }
    }
}

/// Ce qu'un retrait a emporté — le `DeleteOutcome` d'aujourd'hui.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineRemoveOutcome {
    /// Le fichier lui-même est parti (c'était le dernier compte à le garder).
    pub file_deleted: bool,
    /// La fiche du titre aussi (plus aucun fichier pour lui).
    pub meta_deleted: bool,
}

/// D'où le moteur tire les médias.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineEngineSource {
    /// Le serveur Tentacle.
    Tentacle,
    /// Jellyfin en direct.
    Jellyfin,
}

/// Où en est le moteur — JAMAIS un jeton ni une adresse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineEngineStatus {
    /// `null` : personne au nom de qui tirer (pas de jeton en main), ou le
    /// moteur attend encore ce que le serveur déclare.
    pub source: Option<OfflineEngineSource>,
    /// Le serveur prépare l'Allégé lui-même (`offline.serverPrepare`).
    pub server_prepares: bool,
    /// Le moteur a démarré pour le compte de l'appareil : la file tourne.
    pub started: bool,
    /// Transferts en cours, en file et en attente d'une relance — ce qu'une
    /// fermeture interromprait.
    pub pending: i64,
    /// Ce qui tient la plateforme en ce moment.
    pub held: OfflineHoldState,
    /// L'heure de la prochaine relance programmée (millisecondes UTC).
    pub next_wake_at: Option<i64>,
    /// La session en cours est celle du compte de l'APPAREIL : elle voit le hors ligne. Faux
    /// pendant un profil (« Qui regarde ? ») — l'interface n'en montre alors RIEN (D-34,
    /// `offlineSurfaceOf`).
    #[serde(default)]
    pub sees: bool,
    /// Le compte de l'APPAREIL, dont les listes rendent les titres (aussi pendant un profil).
    #[serde(default)]
    pub account: Option<String>,
    /// Ce que l'ouverture de la base a dû faire.
    #[serde(default)]
    pub opening: OfflineOpening,
}

/// Ce que l'ouverture de la base des titres gardés a dû faire (`engine::opening`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineOpening {
    /// Le palier trouvé ; 0 : une base neuve.
    pub found: i64,
    /// La base d'avant a sa copie, à côté.
    pub saved: bool,
    /// Disque plein : la montée attend la prochaine ouverture, les titres se lisent.
    pub climb_deferred: bool,
    /// La base était abîmée : elle a été refaite.
    pub rebuilt: bool,
}

impl From<OpenReport> for OfflineOpening {
    fn from(report: OpenReport) -> Self {
        Self {
            found: report.found,
            saved: report.saved,
            climb_deferred: report.climb_deferred,
            rebuilt: report.rebuilt,
        }
    }
}

impl OfflineEngineStatus {
    pub fn of(opened: &OfflineOpened) -> Self {
        let engine = &opened.engine;
        let (source, server_prepares) = match engine.provider() {
            Some(Provider::Tentacle { prepare, .. }) => (Some(OfflineEngineSource::Tentacle), prepare.is_some()),
            Some(Provider::Jellyfin(_)) => (Some(OfflineEngineSource::Jellyfin), false),
            None => (None, false),
        };
        Self {
            source,
            server_prepares,
            started: opened.started_for.is_some(),
            // Une base qui refuse de compter : rien n'est annoncé en cours.
            pending: engine.pending().unwrap_or(0),
            held: engine.held(),
            next_wake_at: engine.next_wake_at().ok().flatten(),
            sees: opened.ownership == OfflineOwnership::Session && opened.seen_user.is_some(),
            account: opened.account().map(str::to_owned),
            opening: opened.opening.into(),
        }
    }
}
