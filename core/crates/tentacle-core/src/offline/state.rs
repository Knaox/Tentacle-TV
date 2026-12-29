//! L'ÉTAT du hors ligne — ce que le domaine garde d'une intention à la
//! suivante : le moteur ouvert (il tient la base locale et le volume des
//! médias), le compte pour lequel il a démarré, et le réveil programmé.
//!
//! Le TypeScript tenait tout cela dans des variables de module
//! (`engineRuntime.ts`) ; ici c'est la case d'état du domaine
//! (`context.with_state(|offline: &mut OfflineState| …)`).
//!
//! ⚠️ Un emprunt de cet état ne traverse jamais un `.await` : le réseau du
//! moteur (liste des segments, `DELETE` au mieux) part en tâche de fond, HORS
//! de l'emprunt (`runtime/`), et revient par un nouveau pas.

use std::collections::HashMap;

use super::engine::engine::OfflineEngine;
use super::engine::files::Volume;
use super::engine::opening::OpenReport;
use super::rights::OfflineOwner;
use super::runtime::OfflineLocalState;
use super::runtime::device::DeviceState;
use super::runtime::follow::FollowState;
use super::shelf::watch::QueueWatch;
use crate::host::{PullSwitch, TaskHandle};

/// À QUI appartient le hors ligne : au compte avec lequel l'appareil s'est
/// connecté, jamais au profil ouvert par « Qui regarde ? » (`rights`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum OfflineOwnership {
    /// La session du cœur est celle du compte de l'appareil.
    #[default]
    Session,
    /// Un profil est ouvert : le hors ligne reste au compte de l'appareil,
    /// et le moteur tourne avec SON jeton, mis de côté le temps du profil.
    Account(OfflineOwner),
    /// Un profil est ouvert et le compte de l'appareil ne se lit pas : rien
    /// ne part, rien ne se montre.
    Nobody,
}

/// Le moteur ouvert par `engineOpen`.
pub struct OfflineOpened {
    /// Il tient la connexion à `tentacle-local.db` et le volume des médias.
    pub engine: OfflineEngine,
    /// Le même volume, pour ce qui touche le disque sans passer par le moteur.
    pub volume: Volume,
    /// Ce que le client a donné à l'ouverture : rouvrir à l'identique ne
    /// refait rien, ailleurs est refusé tant que le moteur n'est pas fermé.
    pub db_path: String,
    pub media_root: String,
    /// Ce que l'ouverture de la base a dû faire (copie, montée remise, base refaite).
    pub opening: OpenReport,
    /// Le compte de la SESSION quand on a lu, pour la dernière fois, à qui
    /// appartient le hors ligne. Si la session a changé depuis, le moteur
    /// n'adopte rien avant de l'avoir relu (`runtime::refresh`).
    pub seen_user: Option<String>,
    pub ownership: OfflineOwnership,
    /// Le compte pour lequel le moteur a DÉMARRÉ ; `None` tant qu'il ne l'a
    /// pas fait (pas de jeton, ou le serveur n'a pas encore dit ce qu'il sait).
    pub started_for: Option<String>,
    /// Le serveur n'a rien déclaré à temps : le moteur démarre sans attendre
    /// davantage (`runtime/open.rs`).
    pub unheard: bool,
    /// Le moteur tire lui-même les médias (`runtime/pilot.rs`) au lieu de les demander à l'app.
    pub pulls: bool,
    /// L'étiquette de cet appareil pour la préparation du serveur
    /// (`prepare_tag`, dans la base), lue une fois.
    pub prepare_tag: Option<String>,
}

impl OfflineOpened {
    /// Le compte dont on garde et dont on montre les titres ; `None` : personne.
    pub fn account(&self) -> Option<&str> {
        match &self.ownership {
            OfflineOwnership::Session => self.seen_user.as_deref(),
            OfflineOwnership::Account(owner) => Some(&owner.user_id),
            OfflineOwnership::Nobody => None,
        }
    }
}

/// Le réveil programmé : à `due_at`, les relances échues repartent.
pub struct OfflineWake {
    /// L'échéance (heure murale, millisecondes UTC) — celle de `next_wake_at`.
    pub due_at: i64,
    /// Le numéro de CE réveil : une tâche remplacée ne rend pas la case d'une autre.
    pub generation: u64,
    pub task: TaskHandle,
}

#[derive(Default)]
pub struct OfflineState {
    /// Le moteur, une fois ouvert ; `None` : toute intention du moteur est
    /// refusée (`offline_closed`).
    pub opened: Option<OfflineOpened>,
    /// La tâche de réveil en cours, s'il y a une relance à venir.
    pub wake: Option<OfflineWake>,
    pub wake_generation: u64,
    /// La tâche qui attend ce que le serveur déclare avant de démarrer.
    pub starter: Option<TaskHandle>,
    /// Ce qui entoure la LECTURE des titres gardés : le titre en lecture, la
    /// purge programmée, la resynchronisation en vol (`runtime/local.rs`).
    pub local: OfflineLocalState,
    /// Ce que l'appareil a dit de lui (`runtime/device.rs`). Il survit à une fermeture du moteur.
    pub device: DeviceState,
    /// Ce qu'on a mesuré de la file en route (`shelf/watch.rs`).
    pub queue: QueueWatch,
    /// Ce que montrent l'écran verrouillé et la notification (`runtime/follow.rs`).
    pub follow: FollowState,
    /// Les tirages en vol, par fichier, et le numéro de l'ouverture qui les a lancés.
    pub pulls: HashMap<i64, PullSwitch>,
    pub openings: u64,
    /// Les essais : un disque en mémoire à la place du vrai, posé AVANT
    /// `engineOpen` (`runtime::testing`).
    #[cfg(test)]
    pub memory_files: Option<std::rc::Rc<dyn super::engine::files::FileStore>>,
}

impl OfflineState {
    /// Arrête ce qui attend en tâche de fond (réveil, démarrage différé).
    pub fn cancel_tasks(&mut self) {
        if let Some(wake) = self.wake.take() {
            wake.task.cancel();
        }
        if let Some(starter) = self.starter.take() {
            starter.cancel();
        }
        self.local.cancel_tasks();
    }
}
