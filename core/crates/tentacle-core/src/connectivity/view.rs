//! Ce que les écrans lisent de la connectivité — l'état (en ligne, hors ligne
//! de lui-même ou à la main), la cause en mots (les trois cas de
//! `connectivityCase`), la qualité du lien, la base du serveur en migration.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::monitor::Monitor;
use super::retry::RetryPhase;
use crate::library::health::connectivity::{
    ConnectivityCase, ConnectivityCopy, connectivity_case_of, connectivity_copy_here, connectivity_notice_of,
};
use crate::library::health::migration::{MigrationView, MigrationWords, migration_words};
use crate::offline::rules::connectivity::{
    OfflineConnectivityState, OfflineLinkQuality, OfflineNetworkType, OfflineReason, derive_link_quality, derive_state,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectivityView")]
pub struct ConnectivityView {
    pub state: OfflineConnectivityState,
    pub manual: bool,
    /// Joignabilité confirmée ; `null` : pas encore sondée (« checking » : tenue pour joignable).
    pub reachable: Option<bool>,
    pub reason: Option<OfflineReason>,
    /// Le cas à dire, et ses mots ; `null` quand tout répond.
    pub case: Option<ConnectivityCase>,
    pub copy: Option<ConnectivityCopy>,
    pub link_quality: OfflineLinkQuality,
    /// Le réseau de l'appareil ; `null` : il ne l'a pas dit (un ordinateur).
    #[serde(default)]
    pub network: Option<OfflineNetworkType>,
    /// La base du serveur en migration (écran d'attente) — seulement d'un serveur qui le déclare.
    pub migration: Option<MigrationView>,
    /// Les mots de l'écran d'attente de la migration.
    pub migration_words: Option<MigrationWords>,
    /// L'essai demandé par l'utilisateur (« Réessayer », K-2) : `checking` du geste au verdict,
    /// `stillOffline` un instant quand le serveur ne répond toujours pas ; `null` sinon.
    #[serde(default)]
    pub retry: Option<RetryPhase>,
    /// Hors ligne de lui-même : de quelle bascule, et pour quelle cause. Chaque valeur nouvelle se dit une fois (un avis
    /// bref) ; `null` : rien à dire.
    #[serde(default)]
    pub occasion: Option<String>,
}

fn reason_text(reason: OfflineReason) -> &'static str {
    match reason {
        OfflineReason::Backend => "backend",
        OfflineReason::Jellyfin => "jellyfin",
        OfflineReason::Network => "network",
        OfflineReason::Timeout => "timeout",
    }
}

/// La vue du sondeur ; `migration_declared` : le serveur déclare `server.databaseMigration` ;
/// `direct` : la session est en connexion directe (pas de serveur Tentacle à nommer).
pub fn view_of(monitor: &Monitor, migration_declared: bool, direct: bool) -> ConnectivityView {
    let reachable = monitor.hysteresis().reachable;
    let state = derive_state(monitor.manual, reachable);
    // Hors ligne seulement : en ligne, la cause d'une sonde passée ne se dit plus.
    // Un ordinateur ne garde pas la dernière : il montre le retour dès qu'une sonde répond.
    let kept = monitor.said.filter(|_| monitor.network.is_some());
    let cause = (reachable == Some(false))
        .then_some(monitor.reason.or(kept))
        .flatten()
        .map(reason_text);
    let case = connectivity_case_of(cause);
    let auto = state == OfflineConnectivityState::OfflineAuto;
    ConnectivityView {
        state,
        manual: monitor.manual,
        reachable,
        reason: monitor.reason,
        copy: case.map(|case| connectivity_copy_here(case, direct)),
        case,
        link_quality: derive_link_quality(monitor.latency().reachable),
        network: monitor.network,
        migration_words: monitor
            .migration
            .as_ref()
            .filter(|_| migration_declared)
            .map(migration_words),
        migration: monitor.migration.clone().filter(|_| migration_declared),
        // Un essai n'a de sens que hors ligne de lui-même.
        retry: monitor.retry.filter(|_| auto),
        occasion: connectivity_notice_of(auto, cause, monitor.episode, None).map(|notice| notice.occasion),
    }
}
