//! Le LECTEUR vu à travers la porte. Le lecteur vit chez le client ; le moteur
//! de synchronisation, lui, lit sa position plusieurs fois par pas et lui
//! donne des ordres — et la porte est asynchrone. Entre les deux : un
//! INSTANTANÉ que le client pousse (à chaque évènement de son lecteur, et de
//! loin en loin pendant la lecture), que le cœur EXTRAPOLE à l'instant du pas,
//! et sur lequel il applique tout de suite l'effet de ses propres ordres —
//! comme un lecteur le ferait — en attendant que le client dise ce qu'il en
//! est vraiment.
//!
//! Les ordres ne sont pas exécutés ici : ils ressortent du pas
//! (`take_commands`) et partent vers le client comme des évènements.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::engine::{PlayerPort, Precision};

/// Au-delà, un instantané est trop vieux pour porter une position : on n'extrapole plus.
const EXTRAPOLATION_MAX_MS: f64 = 5_000.0;

/// Ce que le client dit de son lecteur, à un instant donné.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtPlayerSnapshot")]
pub struct PlayerSnapshot {
    pub position_seconds: f64,
    pub paused: bool,
    /// Le média est chargé, il peut jouer ; absent : le lecteur ne sait pas le dire.
    #[serde(default)]
    #[ts(optional)]
    pub media_ready: Option<bool>,
    /// Un saut est en vol ; absent : le lecteur ne sait pas le dire.
    #[serde(default)]
    #[ts(optional)]
    pub seeking: Option<bool>,
    /// Le lecteur attend des données (cache vide) : sa position n'avance pas ; absent : il ne sait pas le dire.
    #[serde(default)]
    #[ts(optional)]
    pub buffering: Option<bool>,
    /// La vitesse de lecture en cours ; absente : inchangée.
    #[serde(default)]
    #[ts(optional)]
    pub rate: Option<f64>,
    /// L'heure de l'appareil (ms, celle de `Date.now()`) où il a été relevé.
    pub at_ms: f64,
}

/// Un ordre du moteur à exécuter par le lecteur du client.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "WtPlayerCommand")]
pub enum PlayerCommand {
    Play,
    Pause,
    SeekTo { seconds: f64 },
    SetRate { rate: f64 },
    CancelAutoNext,
    PrimeGesture,
}

/// Le lecteur du client, tel que le cœur se le représente.
#[derive(Clone, Debug)]
pub struct SnapshotPlayer {
    precision: Precision,
    position: f64,
    paused: bool,
    ready: Option<bool>,
    seeking: Option<bool>,
    /// Il attend des données.
    dry: bool,
    rate: f64,
    /// Le lecteur avance VRAIMENT (dit par le client) : c'est alors seulement qu'on extrapole.
    moving: bool,
    /// L'heure de l'appareil à laquelle `position` est vraie.
    anchor_ms: f64,
    /// L'instant du pas en cours.
    now_ms: f64,
    /// Le dernier ordre donné : un instantané relevé avant lui ne dit plus rien.
    commanded_at_ms: f64,
    commands: Vec<PlayerCommand>,
    /// Posé sur une cible : à tant de secondes près ; `None` : ce lecteur n'a pas de règle à lui.
    settles_within: Option<f64>,
}

impl SnapshotPlayer {
    pub fn new(precision: Precision) -> Self {
        Self {
            precision,
            position: 0.0,
            paused: true,
            ready: None,
            seeking: None,
            dry: false,
            rate: 1.0,
            moving: false,
            anchor_ms: 0.0,
            now_ms: 0.0,
            commanded_at_ms: f64::NEG_INFINITY,
            commands: Vec::new(),
            settles_within: None,
        }
    }

    pub fn settles_within(&mut self, seconds: Option<f64>) {
        self.settles_within = seconds;
    }

    /// Un autre titre : tout est à redire, sauf la façon dont ce lecteur se pose.
    pub fn forget(&mut self) {
        let settles_within = self.settles_within;
        *self = Self::new(self.precision);
        self.settles_within = settles_within;
    }

    /// Ouvre un pas à `now_ms` (heure de l'appareil).
    pub fn begin(&mut self, now_ms: f64) {
        self.now_ms = now_ms;
    }

    /// Ce que le client vient de dire de son lecteur. Un instantané relevé
    /// AVANT le dernier ordre du moteur est écarté : il décrit un lecteur qui
    /// n'avait pas encore obéi.
    pub fn apply(&mut self, snapshot: &PlayerSnapshot) -> bool {
        if snapshot.at_ms < self.commanded_at_ms || !snapshot.position_seconds.is_finite() {
            return false;
        }
        self.position = snapshot.position_seconds;
        self.paused = snapshot.paused;
        self.ready = snapshot.media_ready;
        self.seeking = snapshot.seeking;
        self.dry = snapshot.buffering == Some(true);
        if let Some(rate) = snapshot.rate.filter(|rate| rate.is_finite() && *rate > 0.0) {
            self.rate = rate;
        }
        self.anchor_ms = snapshot.at_ms;
        self.moving = !snapshot.paused
            && snapshot.media_ready != Some(false)
            && snapshot.seeking != Some(true)
            && snapshot.buffering != Some(true);
        true
    }

    /// Les ordres donnés pendant le pas, dans l'ordre — à porter au client.
    pub fn take_commands(&mut self) -> Vec<PlayerCommand> {
        std::mem::take(&mut self.commands)
    }

    fn position_now(&self) -> f64 {
        if !self.moving {
            return self.position;
        }
        let age_ms = (self.now_ms - self.anchor_ms).clamp(0.0, EXTRAPOLATION_MAX_MS);
        self.position + age_ms / 1000.0 * self.rate
    }

    /// Pose la position à l'instant du pas, avant d'y appliquer un ordre.
    fn settle(&mut self) {
        self.position = self.position_now();
        self.anchor_ms = self.now_ms;
        self.commanded_at_ms = self.now_ms;
    }
}

impl PlayerPort for SnapshotPlayer {
    fn precision(&mut self) -> Precision {
        self.precision
    }

    fn play(&mut self) {
        self.commands.push(PlayerCommand::Play);
        if self.paused {
            // Un lecteur à qui l'on dit « joue » n'est plus en pause, mais n'avance
            // pas encore : le client dira quand il part.
            self.settle();
            self.paused = false;
            self.moving = false;
        }
    }

    fn pause(&mut self) {
        self.commands.push(PlayerCommand::Pause);
        self.settle();
        self.paused = true;
        self.moving = false;
    }

    fn seek_to(&mut self, seconds: f64) {
        self.commands.push(PlayerCommand::SeekTo { seconds });
        self.settle();
        self.position = seconds;
        self.moving = false;
        if self.seeking.is_some() {
            self.seeking = Some(true);
        }
    }

    fn position_seconds(&mut self) -> f64 {
        self.position_now()
    }

    fn is_paused(&mut self) -> bool {
        self.paused
    }

    fn set_rate(&mut self, rate: f64) {
        self.commands.push(PlayerCommand::SetRate { rate });
        let commanded = self.commanded_at_ms;
        self.settle();
        // Un changement de vitesse ne rend pas caducs les instantanés d'avant lui.
        self.commanded_at_ms = commanded;
        self.rate = rate;
    }

    fn cancel_auto_next(&mut self) {
        self.commands.push(PlayerCommand::CancelAutoNext);
    }

    fn is_media_ready(&mut self) -> Option<bool> {
        self.ready
    }

    fn is_seeking(&mut self) -> Option<bool> {
        self.seeking
    }

    /// Un téléphone n'est posé qu'à l'endroit exact ; sans règle propre au lecteur, le moteur applique la sienne.
    fn is_settled_at(&mut self, target_seconds: f64) -> Option<bool> {
        let within = self.settles_within?;
        let still = self.ready == Some(true) && self.seeking != Some(true) && !self.dry;
        Some(still && (self.position_now() - target_seconds).abs() <= within)
    }

    fn prime_gesture(&mut self) {
        self.commands.push(PlayerCommand::PrimeGesture);
    }
}
