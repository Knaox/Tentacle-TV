//! Les causes ajoutées pour le mobile et la tablette (`problemCatalogMore.ts`, 20/10) — connexion au
//! compte, Famille, Watch Together, hors ligne, notifications, diffusion, écran qui plante. Même
//! forme que le catalogue de base, une seule table (`catalog::cause_entry`).

use super::catalog::{CauseEntry, entry};
use super::types::ProblemActionKey::{
    Back, Dismiss, LowerQuality, ManageOffline, OpenSettings, PlayHere, Rejoin, Retry, SwitchProfile,
};
use super::types::ProblemIcon::{Alert, Bell, Cast, Clock, File, Film, Lock, Server, Storage, User, Users, WifiOff};
use super::types::ProblemPresentation::{Banner, Card, Screen};
use super::types::ProblemSeverity::{Info, Warning};

// ── La connexion au compte ──
pub(super) const WRONG_CREDENTIALS: CauseEntry =
    entry(User, "reasonWrongCredentials", "hintWrongCredentials", &[Retry], false)
        .severity(Warning)
        .presentation(Banner);
pub(super) const ACCOUNT_DISABLED: CauseEntry =
    entry(Lock, "reasonAccountDisabled", "hintAccountAdmin", &[Back], false).presentation(Screen);
pub(super) const ACCOUNT_LOCKED_OUT: CauseEntry =
    entry(Lock, "reasonAccountLockedOut", "hintAccountAdmin", &[Back], false).presentation(Screen);
pub(super) const ACCOUNT_OUTSIDE_SCHEDULE: CauseEntry = entry(
    Clock,
    "reasonAccountOutsideSchedule",
    "hintAccountOutsideSchedule",
    &[Back],
    false,
)
.presentation(Screen);
pub(super) const ACCOUNT_MAX_SESSIONS: CauseEntry = entry(
    Users,
    "reasonAccountMaxSessions",
    "hintAccountMaxSessions",
    &[Retry, Back],
    false,
)
.presentation(Screen);
pub(super) const TOO_MANY_ATTEMPTS: CauseEntry =
    entry(Clock, "reasonTooManyAttempts", "hintTooManyAttempts", &[Retry], true)
        .severity(Warning)
        .presentation(Banner);
pub(super) const DATABASE_MIGRATING: CauseEntry = entry(
    Server,
    "reasonDatabaseMigrating",
    "hintDatabaseMigrating",
    &[Retry],
    true,
)
.severity(Info)
.presentation(Screen);

// ── Famille et droits ──
pub(super) const PROFILE_SESSION_EXPIRED: CauseEntry = entry(
    User,
    "reasonProfileSessionExpired",
    "hintProfileSessionExpired",
    &[SwitchProfile, Back],
    false,
)
.presentation(Screen);
pub(super) const PARENTAL_BLOCKED: CauseEntry = entry(
    Lock,
    "reasonParentalBlocked",
    "hintParentalBlocked",
    &[Back, SwitchProfile],
    false,
);

// ── Watch Together ──
pub(super) const WT_JOIN_FAILED: CauseEntry = entry(
    Users,
    "reasonWtJoinFailed",
    "hintWtJoinFailed",
    &[Rejoin, Dismiss],
    true,
)
.presentation(Banner);
pub(super) const WT_MEMBER_LEFT: CauseEntry = CauseEntry::new(Users, "reasonWtMemberLeft", None, &[], false)
    .severity(Info)
    .presentation(Banner);
pub(super) const WT_MEMBER_DISCONNECTED: CauseEntry = entry(
    WifiOff,
    "reasonWtMemberDisconnected",
    "hintWtMemberDisconnected",
    &[],
    true,
)
.severity(Info)
.presentation(Banner);
pub(super) const WT_ROOM_CLOSED: CauseEntry = entry(Users, "reasonWtRoomClosed", "hintWtRoomClosed", &[Dismiss], false)
    .severity(Info)
    .presentation(Banner);
pub(super) const WT_REMOVED: CauseEntry = CauseEntry::new(Users, "reasonWtRemoved", None, &[Dismiss], false)
    .severity(Warning)
    .presentation(Banner);
pub(super) const WT_INVITE_EXPIRED: CauseEntry =
    entry(Clock, "reasonWtInviteExpired", "hintWtInviteExpired", &[Dismiss], false)
        .severity(Warning)
        .presentation(Banner);
pub(super) const WT_ACCESS_REVOKED: CauseEntry =
    entry(Lock, "reasonWtAccessRevoked", "hintNotAllowed", &[Dismiss], false).presentation(Banner);
pub(super) const WT_ALREADY_IN_GROUP: CauseEntry = entry(
    Users,
    "reasonWtAlreadyInGroup",
    "hintWtAlreadyInGroup",
    &[Dismiss],
    false,
)
.severity(Warning)
.presentation(Banner);
pub(super) const WT_HOST_ONLY: CauseEntry = CauseEntry::new(Users, "reasonWtHostOnly", None, &[Dismiss], false)
    .severity(Info)
    .presentation(Banner);
pub(super) const WT_TITLE_UNAVAILABLE: CauseEntry = entry(
    Film,
    "reasonWtTitleUnavailable",
    "hintWtTitleUnavailable",
    &[Dismiss],
    false,
)
.severity(Warning)
.presentation(Banner);
pub(super) const WT_DESYNC: CauseEntry =
    entry(Users, "reasonWtDesync", "hintWtDesync", &[Rejoin, Back], false).presentation(Card);

// ── Hors ligne ──
pub(super) const TRANSFER_FAILED: CauseEntry = entry(
    Storage,
    "reasonTransferFailed",
    "hintTransferFailed",
    &[Retry, ManageOffline],
    false,
)
.presentation(Banner);
pub(super) const STORAGE_FULL: CauseEntry = entry(
    Storage,
    "reasonStorageFull",
    "hintStorageFull",
    &[ManageOffline, Dismiss],
    false,
)
.presentation(Banner);
pub(super) const WIFI_REQUIRED: CauseEntry = entry(
    WifiOff,
    "reasonWifiRequired",
    "hintWifiRequired",
    &[ManageOffline, Dismiss],
    true,
)
.severity(Info)
.presentation(Banner);
pub(super) const TRANSFER_SOURCE_GONE: CauseEntry = entry(
    File,
    "reasonTransferSourceGone",
    "hintTransferSourceGone",
    &[ManageOffline, Dismiss],
    false,
)
.presentation(Banner);
pub(super) const OFFLINE_RIGHTS_REVOKED: CauseEntry = entry(
    Lock,
    "reasonOfflineRightsRevoked",
    "hintOfflineRightsRevoked",
    &[Back],
    false,
);

// ── Notifications ──
pub(super) const PUSH_DENIED: CauseEntry = entry(
    Bell,
    "reasonPushDenied",
    "hintPushDenied",
    &[OpenSettings, Dismiss],
    false,
)
.severity(Warning)
.presentation(Banner);
pub(super) const PUSH_UNAVAILABLE: CauseEntry = entry(
    Bell,
    "reasonPushUnavailable",
    "hintPushUnavailable",
    &[Retry, Dismiss],
    true,
)
.severity(Warning)
.presentation(Banner);

// ── Diffusion, image dans l'image ──
pub(super) const CAST_FAILED: CauseEntry =
    entry(Cast, "reasonCastFailed", "hintCastFailed", &[Retry, PlayHere], false).presentation(Card);
pub(super) const CAST_LOST: CauseEntry =
    entry(Cast, "reasonCastLost", "hintCastLost", &[PlayHere, Retry], true).presentation(Card);
pub(super) const CAST_FORMAT_UNSUPPORTED: CauseEntry = entry(
    Cast,
    "reasonCastFormatUnsupported",
    "hintCastFormatUnsupported",
    &[PlayHere, LowerQuality],
    false,
)
.presentation(Card);
pub(super) const PIP_UNAVAILABLE: CauseEntry = entry(
    Film,
    "reasonPipUnavailable",
    "hintPipUnavailable",
    &[OpenSettings, Dismiss],
    false,
)
.severity(Info)
.presentation(Banner);

// ── Un écran qui plante en se dessinant ──
pub(super) const RENDER_CRASH: CauseEntry =
    entry(Alert, "reasonRenderCrash", "hintRenderCrash", &[Retry, Back], false).presentation(Screen);
