//! Le LECTEUR d'Octave — `octave/octavePlayer.ts` et ses voisins
//! (`octaveQueueActions.ts`, `sourceCache.ts`, `sourceRetry.ts`,
//! `failureStreak.ts`, `playbackReports.ts`, `engineLoss.ts`,
//! `remoteCommands.ts`), à l'identique : la FILE est ici, le moteur ne reçoit
//! que le titre courant et le suivant.
//!
//! Le moteur audio vit chez l'hôte (mpv, Media3, `<audio>`) : le cœur lui
//! DONNE des ordres (`OctaveEvent::Engine`) et reçoit ce qu'il dit
//! (`octave.playerEngine`). Le cœur décide QUOI jouer.
//!
//! Construction : chaque geste est une fonction PURE de l'état
//! (`&mut OctaveState`) qui rend la liste de ses EFFETS (`Effect`) ; la
//! coquille (`shell`) les exécute — ordres au moteur, attentes de source,
//! rapports d'écoute. L'état n'est jamais emprunté à travers une attente.

pub mod actions;
pub mod artwork_sources;
pub mod aside;
pub mod broken;
pub mod engine;
pub mod fade;
pub mod host_sources;
pub mod model;
mod pace;
mod phone_limits;
#[cfg(not(target_arch = "wasm32"))]
mod phone_sources;
pub mod recovery;
mod refresh;
pub mod reports;
pub mod resolution;
pub mod shell;
pub mod sources;
pub mod start;
mod telling;
pub mod transport;

#[cfg(test)]
mod broken_tests;
#[cfg(test)]
mod host_sources_tests;
#[cfg(test)]
pub mod probe;
#[cfg(test)]
pub(in crate::octave) mod rig;
#[cfg(test)]
mod shuffle_memory_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trace_lines;
#[cfg(test)]
mod trace_rig;
#[cfg(test)]
mod trace_tests;

use std::collections::HashMap;

pub use model::{EngineCommand, EngineEvent, PlayerSnapshot, PositionState};

use self::recovery::Recovery;
use self::reports::Reporter;
use self::sources::SourceBook;
use super::track::TrackRef;
use crate::sound::SoundWatch;

/// Au-delà, plus de passage automatique : c'est l'utilisateur qui décide (`MAX_SKIPS_IN_ROW`).
pub const MAX_SKIPS_IN_ROW: u32 = 3;
/// « Réessaie plus tard » : essais permis pour un titre CHOISI (un seul pour l'enchaînement).
pub const CHOSEN_BUDGET_TRIES: u32 = 3;
/// Au-delà, l'attente d'une source se dit (« Lecture dans un instant… »).
pub const SLOW_START_MS: u64 = 800;
pub const RETRY_MAX_WAIT_MS: f64 = 10_000.0;
/// Après un titre sans source, la file passe au suivant au bout de ce délai.
pub const SKIP_DELAY_MS: u64 = 1_500;

/// Pourquoi un titre démarre : CHOISI par l'utilisateur, ou ENCHAÎNÉ par la
/// file. Un titre choisi n'est jamais sauté sur un échec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Chosen,
    Chained,
}

/// Ce que le lecteur garde, à côté de la file (`OctaveState.queue`).
#[derive(Default)]
pub struct PlayerState {
    pub snapshot: PlayerSnapshot,
    pub position: PositionState,
    /// La clé que le MOTEUR connaît pour une entrée (elle survit à une résolution).
    pub engine_keys: HashMap<String, String>,
    /// L'entrée préchargée comme « suivante » dans le moteur.
    pub next_uid: Option<String>,
    /// … et sa source est la copie gardée.
    pub next_from_device: bool,
    /// Le suivant attend que le courant SONNE.
    pub next_after_start: bool,
    /// Change à chaque départ : ce qui attendait pour un titre d'avant se tait.
    pub play_token: u64,
    /// Les titres sans source d'affilée.
    pub failures: u32,
    /// Le titre que le moteur dit tenir (son dernier état).
    pub engine_track_key: Option<String>,
    /// Le volume du moteur a été repris (au premier état qu'il dit).
    pub attached: bool,
    /// L'hôte veut des sources absolues avec leurs en-têtes (`host_sources.rs`).
    pub absolute_sources: bool,
    /// Le réglage « Transition douce » de l'appareil (ms), que l'hôte donne quand il laisse le cœur
    /// décider du fondu ; 0 : le cœur n'en décide aucun (un hôte qui le fait lui-même, ou coupée).
    pub crossfade_ms: f64,
    pub sources: SourceBook,
    pub reporter: Reporter,
    /// Le suivant (son entrée) dont la source vient d'être redemandée : une fois suffit.
    pub refreshed_next: Option<String>,
    /// Un appel, une autre app : la reprise est-elle due (`broken.rs`) ?
    pub sound: SoundWatch,
    /// Les reprises d'un titre interrompu en plein milieu.
    pub recovery: Recovery,
    /// Change à chaque changement de l'instantané.
    pub revision: u64,
}

/// Ce qu'un geste demande au monde, dans l'ordre.
#[derive(Clone, Debug)]
pub enum Effect {
    /// Un ordre au moteur audio de l'hôte.
    Engine(EngineCommand),
    /// Un rapport d'écoute d'un titre de la bibliothèque (`MusicCall::Playback`).
    Report {
        item_id: String,
        position_ms: f64,
        event: &'static str,
        completed: Option<bool>,
    },
    /// Un titre d'extension écouté au bout (dit à l'extension).
    ExternalPlayed(TrackRef),
    /// Un conseil d'anticipation aux extensions.
    Prefetch { tracks: Vec<TrackRef>, intent: String },
    /// Un titre résolu que le moteur tient : sa source, puis la bascule à chaud.
    SwapResolved {
        resolved: TrackRef,
        live: Vec<String>,
        now_uid: Option<String>,
    },
    /// Attendre la source du titre en cours, puis le lancer ou échouer.
    WaitSource {
        uid: String,
        track: TrackRef,
        token: u64,
        start_ms: f64,
        cause: Cause,
        intent: &'static str,
    },
    /// Chercher la source du suivant, puis la donner au moteur.
    FetchNext { uid: String, track: TrackRef, token: u64 },
    /// Préparer une source d'avance (appui, suivant).
    Warm { track: TrackRef, intent: &'static str },
    /// Passer au suivant après un délai, si rien n'a changé d'ici là.
    SkipLater { token: u64 },
    /// Redemander la source d'une entrée que le moteur tient, et la lui redonner.
    RefreshSource {
        engine_key: String,
        uid: String,
        track: TrackRef,
    },
    /// Un geste a visé un titre indisponible : chaque application le dit.
    Unavailable(Option<TrackRef>),
    /// La lisibilité de ce titre a été apprise.
    Learned(Vec<String>),
}
