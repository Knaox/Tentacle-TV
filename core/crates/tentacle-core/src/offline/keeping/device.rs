//! Ce que l'appareil lit SEUL, ses deux lecteurs réunis : hors ligne, personne ne transcode.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::connectivity::OfflineSystem;
use crate::offline::rules::variants::{
    OfflinePlatformMediaSupport, android_local_support, android_native_support, ios_local_support, ios_native_support,
};

/// L'appareil qui garde.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeepDevice {
    pub system: OfflineSystem,
    /// Sa puce décode l'AV1. Sans elle, un iPhone le lirait en logiciel, sans serveur pour prendre le relais.
    pub av1: bool,
}

impl OfflineKeepDevice {
    pub fn support(self) -> OfflinePlatformMediaSupport {
        let mut support = match self.system {
            OfflineSystem::Ios => ios_local_support(),
            OfflineSystem::Android => android_local_support(),
        };
        if self.system == OfflineSystem::Ios && !self.av1 {
            support.video_codecs.retain(|codec| codec != "av1");
        }
        support
    }

    /// Les conteneurs du lecteur du système : lui ne lit pas les sous-titres rangés dans le fichier.
    pub fn system_player_opens(self, container: &str) -> bool {
        let support = match self.system {
            OfflineSystem::Ios => ios_native_support(),
            OfflineSystem::Android => android_native_support(),
        };
        support.containers.iter().any(|known| known == container)
    }
}
