//! Le CATALOGUE des causes (`problems/problemCatalog.ts`, shared) : pour chacune, son icône, sa
//! phrase (clés de l'espace `errors`, en mots de spectateur), sa phrase d'aide, et les gestes utiles
//! DANS L'ORDRE où les proposer — le premier offert devient l'action principale. `describe_problem`
//! n'en garde que ceux qui peuvent aboutir ici, trois au plus. Les causes du mobile (20/10) sont dans
//! `catalog_more`, celles de base dans `catalog_base` ; la table reste UNE (le `match` ci-dessous
//! est exhaustif).

use super::catalog_base as base;
use super::catalog_more as more;
use super::types::{ProblemActionKey, ProblemCause, ProblemContext, ProblemIcon, ProblemPresentation, ProblemSeverity};

/// `CauseEntry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CauseEntry {
    pub icon: ProblemIcon,
    pub reason: &'static str,
    pub hint: Option<&'static str>,
    /// Une aide propre à la lecture (« La lecture reprendra où elle s'est arrêtée »).
    pub playback_hint: Option<&'static str>,
    /// Une phrase propre à la lecture, quand la générale ne parle pas d'un titre.
    pub playback_reason: Option<&'static str>,
    pub actions: &'static [ProblemActionKey],
    /// Peut se réparer seule : réseau, serveur qui redémarre.
    pub transient: bool,
    /// La gravité, quand elle n'est pas celle du défaut (`transient` → warning, sinon error).
    pub severity: Option<ProblemSeverity>,
    /// La forme, quand la cause l'impose quel que soit le contexte.
    pub presentation: Option<ProblemPresentation>,
}

impl CauseEntry {
    pub(super) const fn new(
        icon: ProblemIcon,
        reason: &'static str,
        hint: Option<&'static str>,
        actions: &'static [ProblemActionKey],
        transient: bool,
    ) -> Self {
        Self {
            icon,
            reason,
            hint,
            playback_hint: None,
            playback_reason: None,
            actions,
            transient,
            severity: None,
            presentation: None,
        }
    }

    pub(super) const fn severity(mut self, severity: ProblemSeverity) -> Self {
        self.severity = Some(severity);
        self
    }

    pub(super) const fn presentation(mut self, presentation: ProblemPresentation) -> Self {
        self.presentation = Some(presentation);
        self
    }
}

/// Une entrée avec sa phrase d'aide (la forme de presque toutes).
pub(super) const fn entry(
    icon: ProblemIcon,
    reason: &'static str,
    hint: &'static str,
    actions: &'static [ProblemActionKey],
    transient: bool,
) -> CauseEntry {
    CauseEntry::new(icon, reason, Some(hint), actions, transient)
}

/// L'entrée d'une cause : le catalogue de base (`catalog_base`) et les ajouts du mobile
/// (`catalog_more`), en UNE table exhaustive.
pub fn cause_entry(cause: ProblemCause) -> CauseEntry {
    use ProblemCause as C;
    match cause {
        C::DeviceOffline => base::DEVICE_OFFLINE,
        C::ServerUnreachable => base::SERVER_UNREACHABLE,
        C::ServerTimeout => base::SERVER_TIMEOUT,
        C::Certificate => base::CERTIFICATE,
        C::InsecureBlocked => base::INSECURE_BLOCKED,
        C::NotTentacle => base::NOT_TENTACLE,
        C::ServerError => base::SERVER_ERROR,
        C::ServerTooOld => base::SERVER_TOO_OLD,
        C::JellyfinUnreachable => base::JELLYFIN_UNREACHABLE,
        C::JellyfinError => base::JELLYFIN_ERROR,
        C::SessionExpired => base::SESSION_EXPIRED,
        C::NotAllowed => base::NOT_ALLOWED,
        C::PlaybackNotAllowed => base::PLAYBACK_NOT_ALLOWED,
        C::ItemNotFound => base::ITEM_NOT_FOUND,
        C::FileMissing => base::FILE_MISSING,
        C::NoCompatibleStream => base::NO_COMPATIBLE_STREAM,
        C::TranscodeNotAllowed => base::TRANSCODE_NOT_ALLOWED,
        C::TranscodeFailed => base::TRANSCODE_FAILED,
        C::SubtitleBurnFailed => base::SUBTITLE_BURN_FAILED,
        C::TooManyStreams => base::TOO_MANY_STREAMS,
        C::ConnectionLost => base::CONNECTION_LOST,
        C::BandwidthTooLow => base::BANDWIDTH_TOO_LOW,
        C::StartTimeout => base::START_TIMEOUT,
        C::SeekTimeout => base::SEEK_TIMEOUT,
        C::DecodeFailed => base::DECODE_FAILED,
        C::EngineFailed => base::ENGINE_FAILED,
        C::OfflineFileMissing => base::OFFLINE_FILE_MISSING,
        C::OfflineFileDamaged => base::OFFLINE_FILE_DAMAGED,
        C::OfflineMode => base::OFFLINE_MODE,
        C::ExtensionMissing => base::EXTENSION_MISSING,
        C::Unknown => base::UNKNOWN,
        C::WrongCredentials => more::WRONG_CREDENTIALS,
        C::AccountDisabled => more::ACCOUNT_DISABLED,
        C::AccountLockedOut => more::ACCOUNT_LOCKED_OUT,
        C::AccountOutsideSchedule => more::ACCOUNT_OUTSIDE_SCHEDULE,
        C::AccountMaxSessions => more::ACCOUNT_MAX_SESSIONS,
        C::TooManyAttempts => more::TOO_MANY_ATTEMPTS,
        C::DatabaseMigrating => more::DATABASE_MIGRATING,
        C::ProfileSessionExpired => more::PROFILE_SESSION_EXPIRED,
        C::ParentalBlocked => more::PARENTAL_BLOCKED,
        C::WtJoinFailed => more::WT_JOIN_FAILED,
        C::WtMemberLeft => more::WT_MEMBER_LEFT,
        C::WtMemberDisconnected => more::WT_MEMBER_DISCONNECTED,
        C::WtRoomClosed => more::WT_ROOM_CLOSED,
        C::WtRemoved => more::WT_REMOVED,
        C::WtInviteExpired => more::WT_INVITE_EXPIRED,
        C::WtAccessRevoked => more::WT_ACCESS_REVOKED,
        C::WtAlreadyInGroup => more::WT_ALREADY_IN_GROUP,
        C::WtHostOnly => more::WT_HOST_ONLY,
        C::WtTitleUnavailable => more::WT_TITLE_UNAVAILABLE,
        C::WtDesync => more::WT_DESYNC,
        C::TransferFailed => more::TRANSFER_FAILED,
        C::StorageFull => more::STORAGE_FULL,
        C::WifiRequired => more::WIFI_REQUIRED,
        C::TransferSourceGone => more::TRANSFER_SOURCE_GONE,
        C::OfflineRightsRevoked => more::OFFLINE_RIGHTS_REVOKED,
        C::PushDenied => more::PUSH_DENIED,
        C::PushUnavailable => more::PUSH_UNAVAILABLE,
        C::CastFailed => more::CAST_FAILED,
        C::CastLost => more::CAST_LOST,
        C::CastFormatUnsupported => more::CAST_FORMAT_UNSUPPORTED,
        C::PipUnavailable => more::PIP_UNAVAILABLE,
        C::RenderCrash => more::RENDER_CRASH,
    }
}

/// QUOI : le titre de chaque contexte (`CONTEXT_TITLES`).
pub fn context_title(context: ProblemContext) -> &'static str {
    use ProblemContext as X;
    match context {
        X::PlaybackStart => "titlePlaybackStart",
        X::PlaybackStopped => "titlePlaybackStopped",
        X::OfflinePlayback => "titleOfflinePlayback",
        X::Page => "titlePage",
        X::Connect => "titleConnect",
        X::SignIn => "titleSignIn",
        X::Pairing => "titlePairing",
        X::Action => "titleAction",
        X::Extension => "titleExtension",
        X::WatchTogether => "titleWatchTogether",
        X::OfflineTransfer => "titleOfflineTransfer",
        X::Notifications => "titleNotifications",
        X::Cast => "titleCast",
        X::PictureInPicture => "titlePictureInPicture",
        X::Profile => "titleProfile",
        X::Screen => "titleScreen",
    }
}

/// Les libellés des actions (`ACTION_LABELS`) ; « Retour » dit où l'on va quand c'est la fiche.
pub fn action_label(key: ProblemActionKey) -> &'static str {
    use ProblemActionKey as A;
    match key {
        A::Retry => "actionRetry",
        A::LowerQuality => "actionLowerQuality",
        A::OtherVersion => "actionOtherVersion",
        A::WithoutSubtitles => "actionWithoutSubtitles",
        A::PlayOnline => "actionPlayOnline",
        A::OfflineLibrary => "actionOfflineLibrary",
        A::GoOnline => "actionGoOnline",
        A::SignIn => "actionSignIn",
        A::EditAddress => "actionEditAddress",
        A::Back => "actionBack",
        A::OpenSettings => "actionOpenSettings",
        A::ManageOffline => "actionManageOffline",
        A::Rejoin => "actionRejoin",
        A::SwitchProfile => "actionSwitchProfile",
        A::PlayHere => "actionPlayHere",
        A::Dismiss => "actionDismiss",
    }
}

/// Les contextes de LECTURE (`PLAYBACK_CONTEXTS`) : « Retour » y ramène à la fiche.
pub fn is_playback_context(context: ProblemContext) -> bool {
    matches!(
        context,
        ProblemContext::PlaybackStart | ProblemContext::PlaybackStopped | ProblemContext::OfflinePlayback
    )
}
