//! CE QUE L'ÉCRAN MONTRE d'une séance, et ce que le moteur en DIT : l'évènement `session` du domaine `playback`, une
//! nouvelle à la fois, dans l'ordre. L'écran garde la dernière de chaque sorte ; une app qui en a manqué (gelée en
//! arrière-plan) relit tout d'un coup (`readSession`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::native::PlayerMotion;
use super::order::{PlayerEngine, PlayerOrder};
use super::screen::PlayerScreen;
use super::wait::PlayerWaiting;
use crate::playback::overlay::PlaybackOverlayView;
use crate::playback::problems::{ProblemActionKey, ProblemModel};
use crate::playback::quality::{QualityDrop, QualityDropNoticeView, QualityPreset, SourceQuality};
use crate::playback::recovery::OutageNoticeModel;
use crate::playback::watch::{WatchItem, WatchTrack};

/// Où en est l'ouverture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PlayerOpening {
    /// Le titre ou son flux se préparent.
    #[default]
    Pending,
    /// Le flux est remis au lecteur.
    Ready,
    /// Il n'y en aura pas : `problem` dira pourquoi.
    Failed,
}

/// La qualité servie, et ce qu'on peut choisir.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerQuality {
    /// Les paliers proposés, « Originale » en tête ; vide : aucun choix.
    pub ladder: Vec<QualityPreset>,
    /// « Auto » est armé : aucun choix fait à la main pour ce titre.
    pub auto: bool,
    /// Le débit du palier réellement servi ; `null` : « Originale ».
    pub bitrate: Option<f64>,
    /// La définition et les plages de la source.
    pub source: Option<SourceQuality>,
    /// Pourquoi la qualité baisse ; `null` : elle ne baisse pas.
    pub drop: Option<QualityDrop>,
    /// Un palier plus léger existe.
    pub can_lower: bool,
}

impl Default for PlayerQuality {
    fn default() -> Self {
        Self {
            ladder: Vec::new(),
            auto: true,
            bitrate: None,
            source: None,
            drop: None,
            can_lower: false,
        }
    }
}

/// Un titre GARDÉ : les pistes de son fichier, telles que le lecteur les a listées. Leur `index` est leur rang.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerKept {
    /// Une version allégée, plutôt que le fichier d'origine.
    pub light: bool,
    /// La largeur de l'image, dès que le lecteur la connaît.
    pub width: Option<f64>,
    pub audio: Vec<WatchTrack>,
    pub subtitles: Vec<WatchTrack>,
    pub audio_on: Option<f64>,
    pub subtitle_on: Option<f64>,
}

/// L'état d'une séance.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayerSessionState {
    pub opening: PlayerOpening,
    /// Le lecteur qui lit ce flux.
    pub engine: PlayerEngine,
    /// Les pistes choisies, par leur index chez Jellyfin ; `null` : aucune (sous-titre), ou un titre gardé.
    pub audio: Option<f64>,
    pub subtitle: Option<f64>,
    /// La version lue, si ce n'est pas la première.
    pub version: Option<String>,
    /// D'où part ce titre : l'instant demandé, sinon la reprise ; `null` : du début.
    pub first_seconds: Option<f64>,
    /// Le serveur prépare ce flux (conversion).
    pub prepared: bool,
    pub quality: PlayerQuality,
    /// Le titre se lit sur l'appareil.
    pub kept: Option<PlayerKept>,
    /// Une erreur est tue : Jellyfin est en panne, le flux se rouvrira — on attend.
    pub silenced: bool,
    /// Aucun échec ne se montre en ce moment (panne de Jellyfin, ou reprise juste après).
    pub holds_errors: bool,
    /// Le message de la panne ; son compte à rebours est à l'écran (`outageSeen` le finit).
    pub outage: Option<OutageNoticeModel>,
    /// Un échec se diagnostique : l'attente reste à l'écran.
    pub diagnosing: bool,
    /// L'échec, en mots et en gestes.
    pub problem: Option<ProblemModel>,
    /// Le fichier gardé n'est plus sur l'appareil.
    pub missing_file: bool,
    /// Une attente à montrer (téléphone, tablette).
    pub waiting: Option<PlayerWaiting>,
    /// Où va le film, en secondes, tant qu'un saut n'a pas atterri : la barre le montre à la place de la position.
    pub seek_target: Option<f64>,
    /// Ce titre est celui de la salle « Regarder ensemble » : « Lecture » se demande (`PlayerGesture::Play`).
    pub in_room: bool,
    /// Ce qu'un téléphone montre autour du film ; `null` au bureau, qui a son habillage.
    pub screen: Option<PlayerScreen>,
}

/// « Vous regardez encore ? »
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerPresence {
    /// Rien à montrer.
    Quiet,
    /// La question : le temps qui reste, la durée du décompte (millisecondes). Redite chaque seconde.
    Asking { remaining_ms: f64, countdown_ms: f64 },
    /// Sans réponse : « Lecture en pause ».
    Paused,
}

/// Où l'app doit aller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerExit {
    /// Ce titre n'a pas de flux (une série) : son épisode à lire.
    Episode { item_id: String },
    /// Ni flux, ni épisode : sa fiche.
    Page { item_id: String },
    /// Enchaîner sur le titre suivant (`item.nextEpisode`).
    Next,
    /// La lecture est finie, rien ne suit.
    End,
    /// Un geste d'un échec que la séance ne sait pas faire : se connecter, voir ce qui est gardé, revenir… (téléphone).
    App { key: ProblemActionKey },
}

/// Une nouvelle de la séance.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum PlayerSessionNews {
    /// Le titre : ses noms, ses pistes, ses voisins. Dit une fois.
    Item {
        item: Box<WatchItem>,
    },
    /// Le titre n'a pas pu se lire (code fermé) : `state.problem` suit.
    ItemRefused {
        code: String,
    },
    State {
        state: Box<PlayerSessionState>,
    },
    /// Un ordre au lecteur.
    Order {
        order: PlayerOrder,
    },
    /// Le bouton de saut, la carte de la suite.
    Overlay {
        view: Box<PlaybackOverlayView>,
    },
    Presence {
        presence: PlayerPresence,
    },
    /// « Qualité réduite » : à dire une fois. `forgettable` : le compte sait retenir « Ne plus afficher ».
    QualityNotice {
        notice: QualityDropNoticeView,
        forgettable: bool,
    },
    Leave {
        to: PlayerExit,
    },
}

/// Tout ce qu'une séance a dit et qui vaut encore : ce que relit une app qui a manqué des nouvelles.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerSessionReading {
    pub item: Option<Box<WatchItem>>,
    pub state: PlayerSessionState,
    /// Le dernier flux remis au lecteur.
    pub load: Option<Box<super::order::PlayerLoad>>,
    pub overlay: Option<PlaybackOverlayView>,
    pub presence: PlayerPresence,
    /// Un lecteur tenu en natif : où il en est.
    pub motion: Option<PlayerMotion>,
}
