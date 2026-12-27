//! Ce que le lecteur DIT de lui-même : un état observable (un signal tenu par
//! le shell, que la plateforme renouvelle), jamais une règle. Le moteur
//! Tentacle lit ces faits (position, tampon, pistes, paramètres vidéo) et en
//! tire l'habillage, les rapports, le verdict HDR, la reprise.

use serde::{Deserialize, Serialize};

use super::request::{PlayerTrackId, SubtitleChoice};

/// Où en est le flux ouvert.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerPhase {
    /// Rien d'ouvert (avant `load`, après `stop`).
    #[default]
    Idle,
    /// `load` reçu, le flux s'ouvre (mpv `start-file` → `file-loaded`).
    Loading,
    /// Le flux est ouvert : en lecture ou en pause (`paused`).
    Ready,
    /// Arrivé au bout (mpv `eof-reached` / `end-file` raison `eof` ; web `ended`).
    Ended,
    /// Plus rien ne viendra de ce flux : voir `error`.
    Failed,
}

/// La sorte d'une piste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerTrackKind {
    Audio,
    Subtitle,
}

/// Une piste VUE PAR LE MOTEUR DE LECTURE (mpv `track-list`, `audioTracks` /
/// `textTracks` du navigateur, pistes d'hls.js). Le moteur Tentacle la relie
/// à un flux de Jellyfin (rang parmi les pistes de même sorte, `container_index`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTrack {
    pub id: PlayerTrackId,
    pub kind: PlayerTrackKind,
    /// Index du flux dans le conteneur (mpv `ff-index`), s'il est connu.
    pub container_index: Option<i64>,
    pub language: Option<String>,
    pub title: Option<String>,
    /// Codec au sens de ffmpeg (`aac`, `eac3`, `subrip`, `hdmv_pgs_subtitle`…).
    pub codec: Option<String>,
    pub channels: Option<u32>,
    pub default: bool,
    pub forced: bool,
    /// Ajoutée depuis un fichier à part : sa clé (`ExternalSubtitle::key`).
    pub external_key: Option<String>,
}

/// La couleur d'une image : primaires, transfert, pic du signal. Les noms
/// sont ceux de mpv (`bt.2020`, `pq`, `hlg`, `bt.1886`…) ; le web y pose les
/// équivalents qu'il sait lire. Jamais renommés : le verdict HDR les lit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorParams {
    pub primaries: Option<String>,
    pub transfer: Option<String>,
    /// mpv `sig-peak` (multiple du blanc SDR), si connu.
    pub signal_peak: Option<f64>,
    /// Métadonnées Dolby Vision présentes (mpv : `dovi` dans les paramètres).
    pub dolby_vision: Option<bool>,
}

/// Les paramètres de l'image affichée. Le verdict HDR se lit sur le COUPLE
/// source / sortie, jamais sur l'un des deux (CLAUDE.md, « Linux ») : sur un
/// écran laissé en HDR, une source SDR sort elle aussi en PQ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoParams {
    pub width: u32,
    pub height: u32,
    pub fps: Option<f64>,
    /// Codec vidéo décodé (`hevc`, `h264`, `av1`…).
    pub codec: Option<String>,
    /// mpv `video-params` : la source.
    pub source: ColorParams,
    /// mpv `video-target-params` : ce que la sortie produit. `None` quand le
    /// chemin ne le dit pas (API de rendu sous X11, navigateur) : verdict HDR
    /// INCONNU, jamais un faux « non ».
    pub target: Option<ColorParams>,
    /// Décodage matériel en cours (mpv `hwdec-current` ≠ `no`), si connu.
    pub hardware_decoding: Option<bool>,
    /// Le décodeur RÉELLEMENT pris (mpv `hwdec-current` tel quel : `d3d11va`, `no`…), si connu.
    #[serde(default)]
    pub decoder: Option<String>,
}

/// Un intervalle de temps du flux, en secondes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: f64,
    pub end: f64,
}

/// Pourquoi le lecteur a échoué — une liste FERMÉE : jamais un message brut
/// (une erreur réseau peut porter une adresse ou un jeton).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerErrorCode {
    /// Le flux n'arrive pas (réseau, 4xx/5xx, délai).
    Network,
    /// Le flux arrive mais ne se décode pas.
    Decode,
    /// Conteneur ou codec que ce moteur ne lit pas (le web : `MEDIA_ERR_SRC_NOT_SUPPORTED`).
    Unsupported,
    /// Le fichier local d'un titre gardé a disparu.
    MediaMissing,
    /// Le moteur de lecture lui-même manque ou s'est arrêté (libmpv absente, plantage).
    EngineFailed,
    /// Ouverture interrompue par un autre `load` ou `stop` (rien à montrer).
    Aborted,
    Unknown,
}

/// Une erreur du lecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerError {
    pub code: PlayerErrorCode,
    /// Le code numérique du moteur (erreur de mpv, `MediaError.code`), pour les journaux.
    pub engine_code: Option<i64>,
    /// Plus rien ne viendra de ce flux (sinon : le lecteur se rattrape seul).
    pub fatal: bool,
}

/// L'état observable du lecteur. Renouvelé par la plateforme à chaque fait
/// (position au plus ~10 fois par seconde : le shell n'écrit le signal que
/// s'il CHANGE). Positions et durées en secondes DU FLUX.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    /// Numéro de l'ouverture en cours (1 au premier `load`) : un avis d'une
    /// ouverture précédente se reconnaît et s'écarte.
    pub load_id: u64,
    pub phase: PlayerPhase,
    /// En pause (demandée, ou ouverture en pause).
    pub paused: bool,
    /// En attente de données (mpv `paused-for-cache` ; web `waiting`).
    pub buffering: bool,
    /// Un `seek` est en vol.
    pub seeking: bool,
    /// Une première image a été montrée depuis l'ouverture.
    pub started: bool,
    /// `None` : pas encore connue (le `NaN` d'un lecteur web).
    pub position_seconds: Option<f64>,
    pub duration_seconds: Option<f64>,
    /// Où le dernier saut l'envoyait, depuis l'ouverture. Un fait : le moteur dit si l'on y est arrivé.
    pub aimed_seconds: Option<f64>,
    /// Ce qui est déjà en mémoire, pour la barre (mpv `demuxer-cache-state` ;
    /// web `buffered`).
    pub buffered: Vec<TimeRange>,
    /// Ce que le flux reçoit en ce moment, en bits/s ; zéro : sa réserve est pleine, ou l'on ne sait pas.
    pub input_bps: f64,
    pub rate: f64,
    /// Volume de 0 à 1.
    pub volume: f64,
    pub muted: bool,
    pub audio_tracks: Vec<PlayerTrack>,
    pub subtitle_tracks: Vec<PlayerTrack>,
    pub current_audio: Option<PlayerTrackId>,
    pub current_subtitle: SubtitleChoice,
    pub video: Option<VideoParams>,
    pub error: Option<PlayerError>,
    /// L'image dans l'image est ouverte.
    pub pip_active: bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            load_id: 0,
            phase: PlayerPhase::Idle,
            paused: true,
            buffering: false,
            seeking: false,
            started: false,
            position_seconds: None,
            duration_seconds: None,
            aimed_seconds: None,
            buffered: Vec::new(),
            input_bps: 0.0,
            rate: 1.0,
            volume: 1.0,
            muted: false,
            audio_tracks: Vec::new(),
            subtitle_tracks: Vec::new(),
            current_audio: None,
            current_subtitle: SubtitleChoice::Off,
            video: None,
            error: None,
            pip_active: false,
        }
    }
}

impl PlayerState {
    /// La lecture avance vraiment : ouverte, pas en pause, pas en attente.
    pub fn is_playing(&self) -> bool {
        self.phase == PlayerPhase::Ready && !self.paused && !self.buffering
    }
}

/// Un fait PONCTUEL du lecteur, que l'état ne garde pas (deux avis dans la
/// même image ne doivent pas se fondre en un). Chacun porte le `load_id` de
/// l'ouverture qui l'a produit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PlayerNotice {
    /// Le flux est ouvert (mpv `file-loaded` ; web `loadedmetadata`).
    Loaded { load_id: u64 },
    /// Première image montrée.
    FirstFrame { load_id: u64 },
    /// Un `seek` a atterri, à cette position.
    SeekCompleted { load_id: u64, position_seconds: f64 },
    /// La lecture a démarré ou s'est mise en pause (y compris par le système :
    /// touches média, casque débranché) — Watch Together le relaie.
    PlayStateChanged { load_id: u64, paused: bool },
    /// Arrivé au bout du flux.
    Ended { load_id: u64 },
    /// Une erreur (fatale ou non).
    Failed { load_id: u64, error: PlayerError },
    /// La liste des pistes a changé (ouverture, sous-titre ajouté).
    TracksChanged { load_id: u64 },
    /// La piste audio demandée n'existe pas dans ce que le moteur lit (le
    /// navigateur ne sait pas décoder ce son en lecture directe) : à demander
    /// au serveur, converti.
    AudioTrackMissing { load_id: u64 },
    /// L'image dans l'image s'est fermée d'elle-même (la croix de sa fenêtre,
    /// le système) — `true` : l'utilisateur veut revenir au lecteur.
    PipClosed { restore: bool },
    /// L'incrustation qu'on rend au lecteur a grandi jusqu'à la place de la vidéo : la page du lecteur s'ouvre dessous,
    /// avant qu'elle ne la rende (macOS).
    PipGrown,
}
