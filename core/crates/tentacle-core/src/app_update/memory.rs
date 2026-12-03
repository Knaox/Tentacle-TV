//! Ce que l'APPAREIL retient des mises à jour d'un lancement à l'autre (stockage de
//! l'app, clé `tentacle_app_update`), et le réglage « Ne plus m'informer des mises à
//! jour » (`tentacle_app_update_quiet`).
//!
//! Le verdict « obligatoire » n'y est JAMAIS : il renaît du manifeste relu en ligne —
//! sans réseau, l'app s'ouvre.
//!
//! ⚠️ Les deux clés et les champs du JSON traversent le stockage : ils ne se renomment pas.

use serde::{Deserialize, Serialize};

use super::version::Version;

/// La mémoire des mises à jour de cet appareil.
pub const MEMORY_KEY: &str = "tentacle_app_update";
/// « Ne plus m'informer des mises à jour » : présent et « 1 » = allumé.
pub const QUIET_KEY: &str = "tentacle_app_update_quiet";
/// « Plus tard » sur une importante : rappel le lendemain.
pub const LATER_SECONDS: i64 = 24 * 60 * 60;
/// Borne de la liste des versions revenues en arrière (un fichier trafiqué ne grossit pas).
const MAX_BAD_VERSIONS: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeviceMemory {
    /// La dernière NORMALE déjà annoncée : une fois par version.
    pub seen_normal: String,
    /// « Plus tard » : l'importante de référence remise à `snoozed_until` (secondes Unix).
    pub snoozed_key: String,
    pub snoozed_until: i64,
    /// Versions revenues en arrière sur CET appareil : jamais reproposées.
    pub bad_versions: Vec<String>,
    /// `issuedAt` du dernier manifeste accepté : un plus ancien (rejoué) est refusé.
    pub last_issued_at: i64,
}

impl DeviceMemory {
    /// Relit la mémoire ; un texte absent, abîmé ou trafiqué rend la mémoire vide.
    pub fn read(stored: Option<&str>) -> Self {
        let mut memory: Self = stored
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        memory.bad_versions.truncate(MAX_BAD_VERSIONS);
        memory
    }

    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// `release` : le nom de la sortie (`release_label` : « 1.51.0 », ou « 1.50.0+1538123 » sur `dev`).
    pub fn is_bad(&self, release: &str) -> bool {
        self.bad_versions.iter().any(|bad| bad == release)
    }

    /// Une importante remise à plus tard est-elle encore en attente ?
    pub fn snoozed(&self, key: &str, now: i64) -> bool {
        !key.is_empty() && self.snoozed_key == key && now < self.snoozed_until
    }

    /// La sortie n'a pas démarré sur cet appareil : on ne la reproposera plus (`version` : son nom,
    /// build compris sur le canal `dev` — le build suivant, lui, sera proposé).
    pub fn remember_bad(&mut self, version: &str) {
        if Version::parse(version).is_none() || self.bad_versions.iter().any(|bad| bad.as_str() == version) {
            return;
        }
        if self.bad_versions.len() >= MAX_BAD_VERSIONS {
            self.bad_versions.remove(0);
        }
        self.bad_versions.push(version.to_owned());
    }

    /// Un manifeste accepté : sa date d'émission devient le plancher du rejeu.
    pub fn accept(&mut self, issued_at: i64) {
        self.last_issued_at = self.last_issued_at.max(issued_at);
    }
}

/// Le réglage stocké → allumé ?
pub fn quiet_on(stored: Option<&str>) -> bool {
    stored == Some("1")
}
