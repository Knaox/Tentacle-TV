//! CE QU'UNE SÉANCE RETIENT, d'un fait à l'autre. Les fils qui la mènent sont à côté (`opening`, `negotiate`,
//! `aside`, `outage`, `problem`…) ; rien ici n'attend ni ne parle au réseau.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::ahead::Ahead;
use super::aside::Aside;
use super::away::Away;
use super::choice::EngineSeat;
use super::order::{PlayerEngine, PlayerLoad};
use super::outage::Outage;
use super::overlay::Passages;
use super::port::Port;
use super::presence::{Presence, Remembered};
use super::problem::Trouble;
use super::quality::{AutoCap, DropHint, Tier};
use super::report::{PlayerFacts, PlayerPhase, PlayerTracks};
use super::reports::Mailbox;
use super::room::RoomPort;
use super::screen::{ScreenMemory, file_gone};
use super::setup::{PlayerDevice, PlayerNeighbours, PlayerSetup, PlayerTarget};
use super::view::{PlayerKept, PlayerOpening, PlayerQuality, PlayerSessionState};
use super::wait::Waits;
use crate::offline::engine::local_playback::OfflineLocalSource;
use crate::playback::open::{PlaybackOpenFailure, PlaybackOpening};
use crate::playback::quality::{QualityDrop, QualityPreset, SourceQuality};
use crate::playback::watch::WatchItem;
use crate::sound::SoundWatch;

/// Les séances ouvertes, et ce qui leur survit.
#[derive(Default)]
pub(super) struct PlayerSessions {
    pub last: u32,
    pub open: BTreeMap<u32, Session>,
    /// Le titre visé avant « Lire ».
    pub ahead: Option<Ahead>,
    /// « Vous regardez encore ? » : le compteur du lecteur d'avant.
    pub remembered: Option<Remembered>,
    /// Le message de panne déjà vu : le titre suivant ne le redit pas.
    pub outage_seen: Option<String>,
    /// Les baisses de qualité déjà dites dans ce lancement.
    pub drops_told: Vec<String>,
    /// La séance dont le lecteur est dans la salle « Regarder ensemble ».
    pub in_place: Option<u32>,
    /// La santé de Jellyfin s'écoute (une fois par moteur).
    pub listening: bool,
}

/// Pourquoi l'ouverture n'a rien donné.
#[derive(Clone, Debug)]
pub(super) enum Refused {
    /// Jellyfin, ou les droits du compte.
    Answer(PlaybackOpenFailure),
    /// Le moteur (code fermé).
    Code(&'static str),
}

pub(super) struct Session {
    pub target: PlayerTarget,
    pub setup: PlayerSetup,
    pub neighbours: Option<PlayerNeighbours>,
    /// Le titre ; `Err` : il n'a pas pu se lire.
    pub item: Option<Result<Rc<WatchItem>, &'static str>>,
    pub opening: PlayerOpening,
    pub refused: Option<Refused>,
    /// Les pistes choisies, par l'index de Jellyfin.
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
    /// Une autre version du titre que la première.
    pub version: Option<String>,
    /// L'instant demandé, s'il est dans le film.
    pub start: Option<f64>,
    /// Le palier choisi à la main ; `None` : « Originale ».
    pub tier: Option<Tier>,
    pub auto: bool,
    /// Le plafond « Auto » de l'ouverture en cours.
    pub cap: Option<AutoCap>,
    pub ladder: Vec<QualityPreset>,
    pub source: Option<SourceQuality>,
    pub drop: Option<QualityDrop>,
    pub drop_seen: Option<QualityDrop>,
    pub stream: Option<Rc<PlaybackOpening>>,
    pub prepared: bool,
    /// On suit une salle : chaque saut tombe à l'image près.
    pub in_group: bool,
    /// La salle rejointe est en pause ou attend : la PREMIÈRE ouverture se fait en pause.
    pub join_paused: bool,
    /// Chaque (re)négociation porte un numéro : le résultat d'une négociation dépassée s'écarte.
    pub negotiation: u64,
    /// La dernière ouverture remise au lecteur.
    pub load: Option<Rc<PlayerLoad>>,
    pub loads: u32,
    pub engine: EngineSeat,
    pub facts: PlayerFacts,
    pub tracks: PlayerTracks,
    /// Les pistes de ce flux ont été reliées à celles du lecteur.
    pub settled: bool,
    pub aside: Aside,
    pub mailbox: Mailbox,
    /// Le fichier gardé qui se lit, et l'heure de sa dernière progression rangée.
    pub kept: Option<Rc<OfflineLocalSource>>,
    pub kept_menu: PlayerKept,
    pub kept_saved: u64,
    pub outage: Outage,
    pub trouble: Trouble,
    pub presence: Presence,
    pub passages: Passages,
    pub waits: Waits,
    /// Ce que l'écran d'un téléphone retient de ce titre.
    pub screen: ScreenMemory,
    pub away: Away,
    /// Le système a coupé le son : une reprise est-elle due ? Et depuis quand le lecteur s'est tu (horloge qui avance).
    pub sound: SoundWatch,
    pub quiet_since: Option<u64>,
    /// Le lecteur tenu en natif, s'il l'est.
    pub port: Port,
    /// Ce lecteur dans une salle « Regarder ensemble ».
    pub room: RoomPort,
    /// Les rappels du compte sur « Qualité réduite ».
    pub drop_hint: DropHint,
    /// La séance se ferme : plus rien n'y change que ses derniers rapports.
    pub closed: bool,
    /// Le dernier état dit.
    pub said: PlayerSessionState,
}

impl Session {
    pub fn new(target: PlayerTarget, setup: PlayerSetup, neighbours: Option<PlayerNeighbours>) -> Self {
        Self {
            version: target.version.clone().filter(|version| !version.is_empty()),
            start: target.start_seconds,
            engine: EngineSeat::of(setup.device),
            room: RoomPort::new(matches!(setup.device, PlayerDevice::Mobile { .. })),
            target,
            setup,
            neighbours,
            item: None,
            opening: PlayerOpening::Pending,
            refused: None,
            audio: None,
            subtitle: None,
            tier: None,
            auto: true,
            cap: None,
            ladder: Vec::new(),
            source: None,
            drop: None,
            drop_seen: None,
            stream: None,
            prepared: false,
            in_group: false,
            join_paused: false,
            negotiation: 0,
            load: None,
            loads: 0,
            facts: PlayerFacts::default(),
            tracks: PlayerTracks::default(),
            settled: false,
            aside: Aside::default(),
            mailbox: Mailbox::default(),
            kept: None,
            kept_menu: PlayerKept::default(),
            kept_saved: 0,
            outage: Outage::default(),
            trouble: Trouble::default(),
            presence: Presence::default(),
            passages: Passages::default(),
            waits: Waits::default(),
            screen: ScreenMemory::default(),
            away: Away::default(),
            sound: SoundWatch::default(),
            quiet_since: None,
            port: Port::default(),
            drop_hint: DropHint::default(),
            closed: false,
            said: PlayerSessionState::default(),
        }
    }

    /// Le titre, une fois chargé.
    pub fn watch(&self) -> Option<&Rc<WatchItem>> {
        self.item.as_ref()?.as_ref().ok()
    }

    /// Où en est la lecture, au temps du FILM ; `None` : le lecteur ne le sait pas.
    pub fn position(&self) -> Option<f64> {
        let seconds = self.facts.position_seconds.filter(|seconds| seconds.is_finite())?;
        Some(seconds + self.offset())
    }

    /// Ce qu'un flux converti a de retard sur le film.
    pub fn offset(&self) -> f64 {
        self.load.as_ref().map_or(0.0, |load| load.offset_seconds)
    }

    pub fn duration(&self) -> Option<f64> {
        self.facts.duration_seconds.map(|seconds| seconds + self.offset())
    }

    /// D'où part ce titre : l'instant demandé, sinon la reprise.
    pub fn first_seconds(&self) -> Option<f64> {
        self.start.or(self.watch().and_then(|watch| watch.resume_seconds))
    }

    /// Le lecteur a échoué.
    pub fn failed(&self) -> bool {
        self.facts.phase == PlayerPhase::Failed
    }

    /// Le débit du palier réellement servi, plafond « Auto » compris.
    pub fn shown_bitrate(&self) -> Option<f64> {
        match &self.cap {
            Some(cap) if self.auto => cap.preset.bitrate,
            _ => self.tier.map(|tier| tier.bitrate),
        }
    }

    /// Le lecteur qui lit ce flux.
    pub fn player(&self) -> PlayerEngine {
        self.load.as_ref().map_or(PlayerEngine::Mpv, |load| load.engine)
    }

    /// Ce que l'écran montre à cet instant.
    pub fn view(&self, direct: bool, behind: bool) -> PlayerSessionState {
        // Au bureau, un fichier gardé qui a disparu a sa page ; sur un téléphone, c'est un échec comme un autre.
        let gone = self.trouble.missing_file && self.on_a_phone();
        let problem = if gone {
            Some(file_gone())
        } else {
            self.problem_model(direct)
        };
        PlayerSessionState {
            screen: self.phone_screen(problem.is_some(), behind),
            opening: self.opening,
            engine: self.player(),
            audio: self.audio,
            subtitle: self.subtitle,
            version: self.version.clone(),
            first_seconds: self.first_seconds(),
            prepared: self.prepared,
            quality: PlayerQuality {
                ladder: self.ladder.clone(),
                auto: self.auto,
                bitrate: self.shown_bitrate(),
                source: self.source,
                drop: self.drop,
                can_lower: self.lighter().is_some(),
            },
            kept: self.kept.as_ref().map(|_| self.kept_menu.clone()),
            silenced: self.outage.silenced,
            holds_errors: self.outage.silenced || self.outage.holds,
            outage: self.outage.notice.clone(),
            diagnosing: self.trouble.diagnosing,
            problem,
            missing_file: self.trouble.missing_file,
            waiting: self.waiting(),
            seek_target: self.waits.target().or_else(|| self.lost_on_the_way()),
            in_room: self.room.on_item,
        }
    }
}
