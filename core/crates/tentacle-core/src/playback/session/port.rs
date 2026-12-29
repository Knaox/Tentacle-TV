//! LA PRISE D'UN LECTEUR NATIF (`native`) : ce qu'on lui a remis, ce qu'il a dit, ce que l'écran en montre. Les ordres de la
//! séance passent tous par `Seat::order`, qui les confie à `port_orders` quand le lecteur en place est tenu en natif ; ce
//! qu'il dit (`native_news`) redevient un rapport ordinaire (`hear`). Le reste de la séance ne voit aucune différence.
//!
//! Le lecteur se monte après l'ordre d'ouvrir (l'app dessine sa vue) : tant qu'il ne s'est pas présenté, le flux et les
//! ordres qui le suivent l'attendent.

use super::native::{
    PlayerCoreOption, PlayerMotion, PlayerNativeOrder, PlayerNativeStream, PlayerNativeTrack, PlayerSteps,
};
use super::order::{PlayerEngine, PlayerLoad, PlayerSubtitle};
use super::port_awake::Awake;
use super::report::{PlayerFacts, PlayerPhase, PlayerTracks};
use super::state::Session;
use crate::playback::engines::handheld_core_options;

/// Le pas des sauts, le même partout : les boutons de l'écran, l'écran verrouillé, la petite fenêtre.
pub const STEPS: PlayerSteps = PlayerSteps {
    back: 10.0,
    forward: 30.0,
};

pub(super) struct Port {
    /// Le lecteur qui s'est présenté.
    pub(super) here: Option<PlayerEngine>,
    /// L'ouverture qu'il a reçue ; 0 : aucune.
    pub(super) given: u32,
    /// Les ordres qui attendent qu'il l'ait.
    pub(super) waiting: Vec<PlayerNativeOrder>,
    /// En pause : ce qu'on VEUT. Le lecteur s'y range, ou dit qu'il s'est arrêté de lui-même.
    pub(super) paused: bool,
    pub(super) rate: f64,
    /// Ce qu'il a dit de cette ouverture.
    pub(super) facts: PlayerFacts,
    pub(super) tracks: PlayerTracks,
    pub(super) listed: Vec<PlayerNativeTrack>,
    /// Jusqu'où le film est chargé, au temps du lecteur.
    pub(super) buffered: Option<f64>,
    /// Quand il s'est mis en pause de lui-même (horloge qui avance).
    pub(super) paused_at: Option<u64>,
    /// La télé vient de dire si elle est en pause, et si c'est son premier mot.
    pub(super) tv_still: Option<(bool, bool)>,
    pub(super) awake: Awake,
    /// L'app est derrière : l'écran n'a rien à apprendre.
    pub(super) hidden: bool,
    pub(super) said: Option<PlayerMotion>,
}

impl Default for Port {
    fn default() -> Self {
        Self {
            here: None,
            given: 0,
            waiting: Vec::new(),
            paused: false,
            rate: 1.0,
            facts: PlayerFacts::default(),
            tracks: PlayerTracks::default(),
            listed: Vec::new(),
            buffered: None,
            paused_at: None,
            tv_still: None,
            awake: Awake::default(),
            hidden: false,
            said: None,
        }
    }
}

impl Port {
    /// Une ouverture commence : ce qui a été dit de la précédente ne vaut plus.
    pub(super) fn opens(&mut self, load: &PlayerLoad) {
        self.waiting.clear();
        self.paused = load.start_paused;
        self.facts = PlayerFacts {
            phase: PlayerPhase::Loading,
            paused: load.start_paused,
            buffering: true,
            ..PlayerFacts::default()
        };
        self.tracks = PlayerTracks::default();
        self.listed.clear();
        self.buffered = None;
        self.paused_at = None;
        self.said = None;
    }
}

/// Un identifiant de mpv : le moteur l'écrit en texte, lui compte.
pub(super) fn track_id(id: Option<&String>) -> Option<f64> {
    id.and_then(|id| id.parse::<f64>().ok())
}

impl Session {
    /// Le lecteur de ce flux, quand l'app le tient en natif.
    pub(super) fn native_player(&self) -> Option<PlayerEngine> {
        let engine = self.load.as_ref()?.engine;
        self.setup.native.contains(&engine).then_some(engine)
    }

    /// Le flux en cours, prêt pour lui. `again` : il l'a déjà eu (sa vue s'est refaite), il reprend où il en était.
    pub(super) fn native_stream(&self, load: &PlayerLoad, again: bool) -> PlayerNativeStream {
        let beside = match &load.subtitle {
            PlayerSubtitle::File { key } => load.files.iter().find(|file| file.key == *key).cloned(),
            _ => None,
        };
        let place = self.port.facts.position_seconds.filter(|_| again);
        let mpv = load.engine == PlayerEngine::Mpv;
        let options = handheld_core_options().iter().filter(|_| mpv);
        PlayerNativeStream {
            load: load.load,
            url: load.url.clone(),
            start_seconds: place.unwrap_or(load.start_seconds),
            paused: self.port.paused,
            rate: self.port.rate,
            audio: track_id(load.audio.as_ref().and_then(|pick| pick.id.as_ref())),
            subtitle: match &load.subtitle {
                PlayerSubtitle::Track { id } => track_id(Some(id)),
                _ => None,
            },
            subtitle_file: beside,
            reserve_seconds: load.reserve_seconds,
            seek_backoff_seconds: load.seek_backoff_seconds,
            duration_seconds: load.duration_seconds.map(|end| (end - load.offset_seconds).max(0.0)),
            title: load.title.clone(),
            subtitle_line: load.subtitle_line.clone(),
            poster_url: load.poster_url.clone(),
            content_type: load.content_type.clone(),
            steps: STEPS,
            options: options
                .map(|(name, value)| PlayerCoreOption {
                    name: (*name).to_owned(),
                    value: (*value).to_owned(),
                })
                .collect(),
        }
    }

    /// Ce que l'écran montre du lecteur natif.
    pub(super) fn motion(&self) -> Option<PlayerMotion> {
        self.native_player()?;
        let load = self.load.as_ref()?;
        let facts = &self.port.facts;
        let still = self.port.paused || facts.buffering || facts.seeking;
        Some(PlayerMotion {
            started: facts.started,
            paused: self.port.paused,
            buffering: facts.buffering,
            ended: facts.phase == PlayerPhase::Ended,
            running: facts.started && facts.phase == PlayerPhase::Ready && !still,
            position_seconds: facts.position_seconds.unwrap_or(load.start_seconds) + load.offset_seconds,
            buffered_seconds: self.port.buffered.map_or(0.0, |until| until + load.offset_seconds),
        })
    }
}
