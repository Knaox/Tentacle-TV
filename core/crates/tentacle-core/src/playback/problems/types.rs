//! Les mots d'un échec (`problems/problemTypes.ts`, shared) : où il arrive, sa cause, ses gestes, son
//! icône, sa gravité et sa forme — le modèle que chaque plateforme rend.
//! ⚠️ Les valeurs d'union et les noms de champs sont ceux du TypeScript : ils traversent les rapports
//! (le code du support, « playbackStart/transcodeFailed ») et ne se renomment jamais.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// `ProblemContext` : où l'échec arrive — il donne le titre (« La lecture n'a pas pu démarrer »).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProblemContext {
    PlaybackStart,
    PlaybackStopped,
    OfflinePlayback,
    Page,
    Connect,
    SignIn,
    Pairing,
    Action,
    Extension,
    WatchTogether,
    OfflineTransfer,
    Notifications,
    Cast,
    PictureInPicture,
    Profile,
    Screen,
}

/// `ProblemCause` : UNE cause, en mots de spectateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProblemCause {
    DeviceOffline,
    ServerUnreachable,
    ServerTimeout,
    Certificate,
    InsecureBlocked,
    NotTentacle,
    ServerError,
    ServerTooOld,
    JellyfinUnreachable,
    JellyfinError,
    SessionExpired,
    NotAllowed,
    PlaybackNotAllowed,
    ItemNotFound,
    FileMissing,
    NoCompatibleStream,
    TranscodeNotAllowed,
    TranscodeFailed,
    SubtitleBurnFailed,
    TooManyStreams,
    ConnectionLost,
    BandwidthTooLow,
    StartTimeout,
    SeekTimeout,
    DecodeFailed,
    EngineFailed,
    OfflineFileMissing,
    OfflineFileDamaged,
    OfflineMode,
    ExtensionMissing,
    // ── Ajouts du mobile (20/10) : `problemCatalogMore.ts` ──
    WrongCredentials,
    AccountDisabled,
    AccountLockedOut,
    AccountOutsideSchedule,
    AccountMaxSessions,
    TooManyAttempts,
    DatabaseMigrating,
    ProfileSessionExpired,
    ParentalBlocked,
    WtJoinFailed,
    WtMemberLeft,
    WtMemberDisconnected,
    WtRoomClosed,
    WtRemoved,
    WtInviteExpired,
    WtAccessRevoked,
    WtAlreadyInGroup,
    WtHostOnly,
    WtTitleUnavailable,
    WtDesync,
    TransferFailed,
    StorageFull,
    WifiRequired,
    TransferSourceGone,
    OfflineRightsRevoked,
    PushDenied,
    PushUnavailable,
    CastFailed,
    CastLost,
    CastFormatUnsupported,
    PipUnavailable,
    RenderCrash,
    Unknown,
}

/// `ProblemActionKey` : un geste offert sous le message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProblemActionKey {
    Retry,
    LowerQuality,
    OtherVersion,
    WithoutSubtitles,
    PlayOnline,
    OfflineLibrary,
    GoOnline,
    SignIn,
    EditAddress,
    Back,
    OpenSettings,
    ManageOffline,
    Rejoin,
    SwitchProfile,
    PlayHere,
    Dismiss,
}

/// `ProblemIcon`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProblemIcon {
    WifiOff,
    Server,
    Shield,
    Lock,
    User,
    File,
    Film,
    Subtitles,
    Gauge,
    Clock,
    Users,
    Puzzle,
    Alert,
    Bell,
    Cast,
    Storage,
    Info,
}

/// `ProblemSeverity` : `info` (un constat), `warning` (gênant, ça peut repartir), `error` (bloqué).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ProblemSeverity {
    Info,
    Warning,
    Error,
}

/// `ProblemPresentation` : un bandeau qui s'efface seul, une carte dans le lecteur, un écran plein.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ProblemPresentation {
    Banner,
    Card,
    Screen,
}

/// Une valeur d'une phrase (`Record<string, string | number>`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum ProblemValue {
    Number(f64),
    Text(String),
}

/// Les valeurs des clés d'une phrase (« {{measured}} »).
pub type ProblemValues = BTreeMap<String, ProblemValue>;

/// `ProblemAvailability` : ce qui est possible ICI — une action n'est offerte que si elle peut
/// aboutir. Absent : le défaut du TypeScript (réessayer et revenir : oui ; le reste : non).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct ProblemAvailability {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_retry: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_lower_quality: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_other_version: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitles_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_play_online: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_offline_library: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_go_back: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_open_settings: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_rejoin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_switch_profile: Option<bool>,
}

/// `ProblemAction` : le geste et son libellé (clé i18n qualifiée, « errors:actionRetry »).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProblemAction {
    pub key: ProblemActionKey,
    pub label_key: String,
}

/// `ProblemDetail` : une ligne des détails techniques, à traduire par la plateforme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProblemDetail {
    pub key: String,
    pub values: ProblemValues,
}

/// `ProblemModel` : le message — quoi, pourquoi, quoi faire, et les détails repliés.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProblemModel {
    pub cause: ProblemCause,
    pub context: ProblemContext,
    pub icon: ProblemIcon,
    /// QUOI — clé i18n qualifiée.
    pub title_key: String,
    /// POURQUOI — clé i18n qualifiée.
    pub reason_key: String,
    /// Une phrase d'aide qui suit la raison (`null` : aucune).
    pub hint_key: Option<String>,
    pub values: ProblemValues,
    /// Une à trois actions ; la première est la principale.
    pub actions: Vec<ProblemAction>,
    /// Les lignes techniques, repliées sous « Détails ».
    pub details: Vec<ProblemDetail>,
    /// La cause peut se réparer seule (réseau, serveur qui redémarre).
    pub transient: bool,
    /// Le code du support (« playbackStart/transcodeFailed »), dit EN PETIT sous le message.
    pub code: String,
    pub severity: ProblemSeverity,
    pub presentation: ProblemPresentation,
}

/// Le nom d'une valeur d'union, tel qu'il traverse (« transcodeFailed »).
pub fn wire_name<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}
