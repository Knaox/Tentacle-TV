//! Les causes du catalogue de BASE (`BASE_CAUSES` de `problemCatalog.ts`) : réseau, serveurs,
//! droits, fichier, conversion, lecture, hors ligne. Les gestes sont dans l'ordre où les proposer.

use super::catalog::{CauseEntry, entry};
use super::types::ProblemActionKey::{
    Back, EditAddress, GoOnline, LowerQuality, OfflineLibrary, OtherVersion, PlayOnline, Retry, SignIn,
    WithoutSubtitles,
};
use super::types::ProblemIcon::{
    Alert, Clock, File, Film, Gauge, Lock, Puzzle, Server, Shield, Subtitles, User, Users, WifiOff,
};

pub(super) const DEVICE_OFFLINE: CauseEntry = entry(
    WifiOff,
    "reasonDeviceOffline",
    "hintDeviceOffline",
    &[Retry, OfflineLibrary, Back],
    true,
);
pub(super) const SERVER_UNREACHABLE: CauseEntry = entry(
    Server,
    "reasonServerUnreachable",
    "hintServerUnreachable",
    &[Retry, EditAddress, Back],
    true,
);
pub(super) const SERVER_TIMEOUT: CauseEntry = entry(
    Clock,
    "reasonServerTimeout",
    "hintServerTimeout",
    &[Retry, LowerQuality, Back],
    true,
);
pub(super) const CERTIFICATE: CauseEntry = entry(
    Shield,
    "reasonCertificate",
    "hintCertificate",
    &[EditAddress, Retry, Back],
    false,
);
pub(super) const INSECURE_BLOCKED: CauseEntry = entry(
    Shield,
    "reasonInsecureBlocked",
    "hintInsecureBlocked",
    &[EditAddress, Back],
    false,
);
pub(super) const NOT_TENTACLE: CauseEntry = entry(
    Server,
    "reasonNotTentacle",
    "hintNotTentacle",
    &[EditAddress, Retry, Back],
    false,
);
pub(super) const SERVER_ERROR: CauseEntry =
    entry(Server, "reasonServerError", "hintServerError", &[Retry, Back], false);
pub(super) const SERVER_TOO_OLD: CauseEntry = entry(Server, "reasonServerTooOld", "hintServerTooOld", &[Back], false);
pub(super) const JELLYFIN_UNREACHABLE: CauseEntry = entry(
    Server,
    "reasonJellyfinUnreachable",
    "hintJellyfinUnreachable",
    &[Retry, Back],
    true,
);
pub(super) const JELLYFIN_ERROR: CauseEntry = CauseEntry {
    playback_reason: Some("reasonJellyfinErrorPlayback"),
    ..entry(
        Server,
        "reasonJellyfinError",
        "hintServerError",
        &[Retry, OtherVersion, Back],
        false,
    )
};
pub(super) const SESSION_EXPIRED: CauseEntry = entry(
    User,
    "reasonSessionExpired",
    "hintSessionExpired",
    &[SignIn, Back],
    false,
);
pub(super) const NOT_ALLOWED: CauseEntry = entry(Lock, "reasonNotAllowed", "hintNotAllowed", &[Back], false);
pub(super) const PLAYBACK_NOT_ALLOWED: CauseEntry = entry(
    Lock,
    "reasonPlaybackNotAllowed",
    "hintPlaybackNotAllowed",
    &[Back],
    false,
);
pub(super) const ITEM_NOT_FOUND: CauseEntry = entry(Film, "reasonItemNotFound", "hintItemNotFound", &[Back], false);
pub(super) const FILE_MISSING: CauseEntry = entry(
    File,
    "reasonFileMissing",
    "hintFileMissing",
    &[OtherVersion, Retry, Back],
    false,
);
pub(super) const NO_COMPATIBLE_STREAM: CauseEntry = entry(
    Film,
    "reasonNoCompatibleStream",
    "hintNoCompatibleStream",
    &[OtherVersion, Back],
    false,
);
pub(super) const TRANSCODE_NOT_ALLOWED: CauseEntry = entry(
    Lock,
    "reasonTranscodeNotAllowed",
    "hintTranscodeNotAllowed",
    &[OtherVersion, Back],
    false,
);
pub(super) const TRANSCODE_FAILED: CauseEntry = entry(
    Server,
    "reasonTranscodeFailed",
    "hintTranscodeFailed",
    &[LowerQuality, Retry, OtherVersion, Back],
    false,
);
pub(super) const SUBTITLE_BURN_FAILED: CauseEntry = entry(
    Subtitles,
    "reasonSubtitleBurnFailed",
    "hintSubtitleBurnFailed",
    &[WithoutSubtitles, Retry, Back],
    false,
);
pub(super) const TOO_MANY_STREAMS: CauseEntry = entry(
    Users,
    "reasonTooManyStreams",
    "hintTooManyStreams",
    &[Retry, Back],
    false,
);
pub(super) const CONNECTION_LOST: CauseEntry = CauseEntry {
    playback_hint: Some("hintConnectionLostPlayback"),
    ..entry(
        WifiOff,
        "reasonConnectionLost",
        "hintConnectionLost",
        &[Retry, Back],
        true,
    )
};
pub(super) const BANDWIDTH_TOO_LOW: CauseEntry = entry(
    Gauge,
    "reasonBandwidthTooLow",
    "hintBandwidthTooLow",
    &[LowerQuality, Retry, Back],
    false,
);
pub(super) const START_TIMEOUT: CauseEntry = entry(
    Clock,
    "reasonStartTimeout",
    "hintStartTimeout",
    &[Retry, LowerQuality, Back],
    false,
);
pub(super) const SEEK_TIMEOUT: CauseEntry = entry(
    Clock,
    "reasonSeekTimeout",
    "hintSeekTimeout",
    &[Retry, LowerQuality, Back],
    false,
);
pub(super) const DECODE_FAILED: CauseEntry = entry(
    Film,
    "reasonDecodeFailed",
    "hintDecodeFailed",
    &[LowerQuality, OtherVersion, Back],
    false,
);
pub(super) const ENGINE_FAILED: CauseEntry =
    entry(Film, "reasonEngineFailed", "hintEngineFailed", &[Retry, Back], false);
pub(super) const OFFLINE_FILE_MISSING: CauseEntry = entry(
    File,
    "reasonOfflineFileMissing",
    "hintOfflineFile",
    &[PlayOnline, Back],
    false,
);
pub(super) const OFFLINE_FILE_DAMAGED: CauseEntry = entry(
    File,
    "reasonOfflineFileDamaged",
    "hintOfflineFile",
    &[PlayOnline, Back],
    false,
);
pub(super) const OFFLINE_MODE: CauseEntry = entry(
    WifiOff,
    "reasonOfflineMode",
    "hintOfflineMode",
    &[GoOnline, OfflineLibrary, Back],
    false,
);
pub(super) const EXTENSION_MISSING: CauseEntry =
    entry(Puzzle, "reasonExtensionMissing", "hintExtensionMissing", &[Back], false);
pub(super) const UNKNOWN: CauseEntry = entry(Alert, "reasonUnknown", "hintUnknown", &[Retry, Back], false);
