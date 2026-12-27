//! L'ÉTAT d'Octave — ce que le cœur garde d'une intention à la suivante : la
//! file de lecture, ses compteurs d'`uid`, les états de lisibilité appris, les
//! titres gardés sur l'appareil, la session reprise. Le TypeScript les tenait
//! dans des variables de module et dans le lecteur ; ici c'est la case d'état
//! du domaine (`context.with_state(|octave: &mut OctaveState| …)`).
//!
//! ⚠️ Un emprunt de cet état ne traverse jamais un `.await` : lire, lâcher,
//! attendre, reprendre.

use serde_json::Value;

use super::extension::ExtensionState;
use super::listening::Listening;
use super::playability::PlayabilityBook;
use super::player::PlayerState;
use super::queue::{QueueState, QueueUids};

#[derive(Default)]
pub struct OctaveState {
    /// La file de lecture en cours (vide : rien ne joue).
    pub queue: QueueState,
    /// Les compteurs d'`uid` des entrées (`q<n>`, `r<n>`).
    pub uids: QueueUids,
    /// Les états de lisibilité appris et les titres gardés sur l'appareil.
    pub book: PlayabilityBook,
    /// Change à CHAQUE changement de la file : un client relit l'instantané
    /// quand il le voit bouger.
    pub revision: u64,
    /// Une session quittée, REPRISE en pause : où le premier « Lecture » posera
    /// le titre (`OctavePlayer.restoredAtMs`). `None` : rien de repris.
    pub restored_at_ms: Option<Value>,
    /// Le lecteur : ce qui joue, le moteur, les sources, les rapports d'écoute.
    pub player: PlayerState,
    /// À quoi tient la musique sur cet appareil, et les écoutes quittées avec leur compte.
    pub listening: Listening,
    /// L'extension qui rend la musique hors bibliothèque, et ce qu'on lui a déjà signalé.
    pub extension: ExtensionState,
    /// Les absents d'un import confiés à l'extension : où en est son opération, par travail du cœur.
    pub import_outside: std::collections::HashMap<String, crate::octave::import::outside::OutsideRun>,
    /// Les imports partis par un lien que l'extension sait aussi lire : relayés si le cœur ne le lit plus.
    pub import_relays: std::collections::HashMap<String, crate::octave::import::relay::ImportRelay>,
    /// Des tirages donnés d'avance, relus en boucle, à la place du hasard de
    /// l'hôte — pour rejouer une suite à l'identique (tests, parité).
    pub(crate) scripted_draws: Option<(Vec<f64>, usize)>,
    /// La mémoire de l'aléatoire par playlist (D-49) mise de côté : la trace de CEF, qui ne la connaît
    /// pas, se rejoue sans elle (`player/trace_rig.rs`).
    pub(crate) shuffle_memory_off: bool,
    /// Combien de listes ont été lancées : un écran y voit qu'un titre a été CHOISI, pas enchaîné.
    pub launches: u64,
    /// La radio d'un titre touché dans une recherche.
    pub radio: super::radio::RadioState,
    /// La lecture continue de la séance (M-17) : ce qui a été suggéré, la demande en vol.
    pub continuation: crate::octave::continuation::ContinuationState,
}

impl OctaveState {
    /// Pose une nouvelle file ; la révision avance.
    pub fn set_queue(&mut self, queue: QueueState) {
        self.queue = queue;
        self.revision += 1;
    }
}
