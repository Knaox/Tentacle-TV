//! Le magasin du rail PAR PROFIL — ses opérations, en règles pures. Pendant
//! de `railProfileStore.ts` (tv-core) : ce que l'identité ACTIVE voit, et ce
//! que chaque geste écrit (quelle clé, quel texte), à l'octet près.
//!
//! Sans identité (pas de session) : la disposition d'appareil, comme avant.
//! L'abonnement et le réveil des écrans restent à l'adaptateur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::profiles::{
    ProfileRailEntry, ProfileRails, RAIL_LIBRARIES_STORAGE_KEY, RAIL_PROFILES_STORAGE_KEY, RAIL_STORAGE_KEY,
    RailLayout, parse_device_rail, parse_library_counts, parse_profile_rails, profile_rail_of, serialize_device_rail,
    serialize_library_counts, serialize_profile_rails,
};
use crate::accounts::js_object::js_set;

/// Ce que l'appareil garde du rail : les trois clés, lues.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RailStore {
    pub rails: ProfileRails,
    pub device: RailLayout,
    pub library_counts: Vec<(String, i64)>,
}

/// Une écriture à faire dans le stockage de l'app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RailWrite {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    pub value: String,
}

/// La disposition servie : celle de l'identité active.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActiveRail {
    pub masquees: Vec<String>,
    pub order: Vec<String>,
    pub setup_done: bool,
    /// Rien : pas de session — la disposition d'appareil.
    pub identity: Option<String>,
}

/// L'identité telle que le magasin la lit : vide vaut « pas de session ».
fn identity_of(identity: Option<&str>) -> Option<&str> {
    identity.filter(|identity| !identity.is_empty())
}

impl RailStore {
    /// Les trois clés du stockage, lues (absentes ou illisibles : rien).
    pub fn read(profiles: Option<&str>, device: Option<&str>, libraries: Option<&str>) -> Self {
        Self {
            rails: parse_profile_rails(profiles),
            device: parse_device_rail(device),
            library_counts: parse_library_counts(libraries),
        }
    }

    /// Ce qu'une identité voit (la sienne, sinon l'héritée — non faite).
    pub fn layout_of(&self, user_id: &str) -> ProfileRailEntry {
        profile_rail_of(&self.rails, &self.device, user_id)
    }

    /// La disposition de l'identité active.
    pub fn active(&self, identity: Option<&str>) -> ActiveRail {
        match identity_of(identity) {
            Some(identity) => {
                let entry = self.layout_of(identity);
                ActiveRail {
                    masquees: entry.masquees,
                    order: entry.order,
                    setup_done: entry.setup_done,
                    identity: Some(identity.to_owned()),
                }
            }
            None => ActiveRail {
                masquees: self.device.masquees.clone(),
                order: self.device.order.clone(),
                setup_done: false,
                identity: None,
            },
        }
    }

    fn has_entry(&self, user_id: &str) -> bool {
        self.rails.iter().any(|(known, _)| known == user_id)
    }

    fn write_rails(&self) -> RailWrite {
        RailWrite {
            key: RAIL_PROFILES_STORAGE_KEY,
            value: serialize_profile_rails(&self.rails),
        }
    }

    /// Modifie la disposition ACTIVE ; rien : rien à changer.
    fn edit_active(
        &mut self,
        identity: Option<&str>,
        change: impl FnOnce(&ActiveRail) -> Option<RailLayout>,
    ) -> Option<RailWrite> {
        let current = self.active(identity);
        let next = change(&current)?;
        let Some(identity) = current.identity else {
            self.device = next;
            return Some(RailWrite {
                key: RAIL_STORAGE_KEY,
                value: serialize_device_rail(&self.device),
            });
        };
        let entry = ProfileRailEntry {
            masquees: next.masquees,
            order: next.order,
            setup_done: current.setup_done,
        };
        js_set(&mut self.rails, &identity, entry);
        Some(self.write_rails())
    }

    /// Masque ou ré-affiche une entrée du rail.
    pub fn toggle(&mut self, identity: Option<&str>, entry_key: &str) -> Option<RailWrite> {
        self.edit_active(identity, |current| {
            let mut masquees = current.masquees.clone();
            if masquees.iter().any(|key| key == entry_key) {
                masquees.retain(|key| key != entry_key);
            } else {
                masquees.push(entry_key.to_owned());
            }
            Some(RailLayout {
                masquees,
                order: current.order.clone(),
            })
        })
    }

    pub fn show_all(&mut self, identity: Option<&str>) -> Option<RailWrite> {
        self.edit_active(identity, |current| {
            (!current.masquees.is_empty()).then(|| RailLayout {
                masquees: Vec::new(),
                order: current.order.clone(),
            })
        })
    }

    pub fn set_order(&mut self, identity: Option<&str>, order: &[String]) -> Option<RailWrite> {
        self.edit_active(identity, |current| {
            (order != current.order.as_slice()).then(|| RailLayout {
                masquees: current.masquees.clone(),
                order: order.to_vec(),
            })
        })
    }

    pub fn reset_order(&mut self, identity: Option<&str>) -> Option<RailWrite> {
        self.edit_active(identity, |current| {
            (!current.order.is_empty()).then(|| RailLayout {
                masquees: current.masquees.clone(),
                order: Vec::new(),
            })
        })
    }

    fn set_entry(&mut self, user_id: &str, layout: RailLayout, setup_done: bool) {
        let entry = ProfileRailEntry {
            masquees: layout.masquees,
            order: layout.order,
            setup_done,
        };
        js_set(&mut self.rails, user_id, entry);
    }

    /// La préconfiguration : enregistre la disposition choisie et la marque faite.
    pub fn complete_setup(&mut self, user_id: &str, layout: &RailLayout) -> Option<RailWrite> {
        if user_id.is_empty() {
            return None;
        }
        self.set_entry(user_id, layout.clone(), true);
        Some(self.write_rails())
    }

    /// « Plus tard » / « Passer » : marque faite, l'héritée devient la sienne.
    pub fn skip_setup(&mut self, user_id: &str) -> Option<RailWrite> {
        if user_id.is_empty() {
            return None;
        }
        let entry = self.layout_of(user_id);
        if entry.setup_done && self.has_entry(user_id) {
            return None;
        }
        self.set_entry(user_id, entry.layout(), true);
        Some(self.write_rails())
    }

    /// « Reproposer » du serveur : la préconfiguration redevient à faire, la disposition gardée.
    pub fn reopen_setup(&mut self, user_id: &str) -> Option<RailWrite> {
        let entry = self
            .rails
            .iter_mut()
            .find(|(known, entry)| known == user_id && entry.setup_done)?;
        if user_id.is_empty() {
            return None;
        }
        entry.1.setup_done = false;
        Some(self.write_rails())
    }

    /// Copie la disposition de `from` chez chacun des autres, préconfiguration marquée faite.
    pub fn apply_layout_to(&mut self, from: &str, to: &[String]) -> Option<RailWrite> {
        if from.is_empty() {
            return None;
        }
        let source = self.layout_of(from).layout();
        let targets: Vec<&String> = to
            .iter()
            .filter(|user_id| !user_id.is_empty() && user_id.as_str() != from)
            .collect();
        if targets.is_empty() {
            return None;
        }
        for user_id in targets {
            self.set_entry(user_id, source.clone(), true);
        }
        Some(self.write_rails())
    }

    /// Le dernier nombre de bibliothèques vu pour cette identité ; rien : jamais vu.
    pub fn library_count(&self, user_id: &str) -> Option<i64> {
        self.library_counts
            .iter()
            .find(|(known, _)| known == user_id)
            .map(|(_, count)| *count)
    }

    /// Retient le nombre de bibliothèques que l'identité voit (écrit seulement s'il change).
    pub fn note_library_count(&mut self, user_id: &str, count: i64) -> Option<RailWrite> {
        if user_id.is_empty() || count < 0 || self.library_count(user_id) == Some(count) {
            return None;
        }
        js_set(&mut self.library_counts, user_id, count);
        Some(RailWrite {
            key: RAIL_LIBRARIES_STORAGE_KEY,
            value: serialize_library_counts(&self.library_counts),
        })
    }
}
