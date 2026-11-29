//! Les DROITS d'un compte — le contrat entre le serveur et l'administration.
//! Pendant de `userRightsContract.ts` (shared, recopié dans le backend).
//!
//! Jellyfin est la SOURCE UNIQUE : chaque droit est un champ de la
//! `UserPolicy` du compte. ⚠️ Les clés traversent le réseau : elles ne se
//! renomment jamais. La liste ne nomme que ce qui a un EFFET dans Tentacle.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les jours d'une plage horaire (`DynamicDayOfWeek` de Jellyfin).
pub const ACCESS_SCHEDULE_DAYS: [&str; 10] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Everyday",
    "Weekday",
    "Weekend",
];

/// Les types de titres SANS classification que Jellyfin sait bloquer (`UnratedItem`).
pub const UNRATED_ITEM_TYPES: [&str; 9] = [
    "Movie",
    "Trailer",
    "Series",
    "Music",
    "Book",
    "LiveTvChannel",
    "LiveTvProgram",
    "ChannelContent",
    "Other",
];

/// `SyncPlayUserAccessType`.
pub const SYNC_PLAY_ACCESS: [&str; 3] = ["CreateAndJoinGroups", "JoinGroups", "None"];

pub const USER_RIGHTS_GROUPS: [&str; 6] = ["account", "libraries", "parental", "playback", "offline", "management"];

/// La forme d'un droit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum UserRightsKind {
    Boolean,
    Integer,
    StringList,
    FolderList,
    UnratedList,
    Schedules,
    Enum,
}

/// La description d'UN droit : son champ Jellyfin, son groupe, sa forme.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsField {
    /// La clé Tentacle (celle du correctif et de `UserRights`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    /// Le champ de la `UserPolicy` Jellyfin.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub jellyfin: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub group: crate::wire::FixedStr,
    pub kind: UserRightsKind,
    /// `integer` : bornes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max: Option<i64>,
    /// `integer` : `null` = « sans limite ».
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub nullable: Option<bool>,
    /// `folderList` : la liste où chaque identifiant doit exister.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub among: Option<crate::wire::FixedStr>,
    /// `enum` : les valeurs permises.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub values: Option<&'static [&'static str]>,
}

const INT32_MAX: i64 = 2_147_483_647;

const fn field(
    key: &'static str,
    jellyfin: &'static str,
    group: &'static str,
    kind: UserRightsKind,
) -> UserRightsField {
    UserRightsField {
        key,
        jellyfin,
        group,
        kind,
        min: None,
        max: None,
        nullable: None,
        among: None,
        values: None,
    }
}

const fn boolean(key: &'static str, jellyfin: &'static str, group: &'static str) -> UserRightsField {
    field(key, jellyfin, group, UserRightsKind::Boolean)
}

const fn integer(
    key: &'static str,
    jellyfin: &'static str,
    group: &'static str,
    min: i64,
    max: i64,
) -> UserRightsField {
    let mut spec = field(key, jellyfin, group, UserRightsKind::Integer);
    spec.min = Some(min);
    spec.max = Some(max);
    spec
}

const fn nullable(mut spec: UserRightsField) -> UserRightsField {
    spec.nullable = Some(true);
    spec
}

const fn folders(key: &'static str, jellyfin: &'static str, group: &'static str) -> UserRightsField {
    let mut spec = field(key, jellyfin, group, UserRightsKind::FolderList);
    spec.among = Some("libraries");
    spec
}

const fn sync_play() -> UserRightsField {
    let mut spec = field("syncPlayAccess", "SyncPlayAccess", "playback", UserRightsKind::Enum);
    spec.values = Some(&SYNC_PLAY_ACCESS);
    spec
}

/// Liste FERMÉE clé Tentacle → champ de la `UserPolicy` Jellyfin, dans
/// l'ordre du contrat (`USER_RIGHTS_KEYS`).
pub const USER_RIGHTS_FIELDS: [UserRightsField; 25] = [
    boolean("isAdministrator", "IsAdministrator", "account"),
    boolean("isDisabled", "IsDisabled", "account"),
    boolean("enableRemoteAccess", "EnableRemoteAccess", "account"),
    integer("maxActiveSessions", "MaxActiveSessions", "account", 0, 1000),
    integer(
        "loginAttemptsBeforeLockout",
        "LoginAttemptsBeforeLockout",
        "account",
        -1,
        1000,
    ),
    boolean("enableAllFolders", "EnableAllFolders", "libraries"),
    folders("enabledFolders", "EnabledFolders", "libraries"),
    nullable(integer(
        "maxParentalRating",
        "MaxParentalRating",
        "parental",
        0,
        INT32_MAX,
    )),
    nullable(integer(
        "maxParentalSubRating",
        "MaxParentalSubRating",
        "parental",
        0,
        INT32_MAX,
    )),
    field(
        "blockUnratedItems",
        "BlockUnratedItems",
        "parental",
        UserRightsKind::UnratedList,
    ),
    field("blockedTags", "BlockedTags", "parental", UserRightsKind::StringList),
    field("allowedTags", "AllowedTags", "parental", UserRightsKind::StringList),
    field(
        "accessSchedules",
        "AccessSchedules",
        "parental",
        UserRightsKind::Schedules,
    ),
    boolean("enableMediaPlayback", "EnableMediaPlayback", "playback"),
    boolean(
        "enableAudioPlaybackTranscoding",
        "EnableAudioPlaybackTranscoding",
        "playback",
    ),
    boolean(
        "enableVideoPlaybackTranscoding",
        "EnableVideoPlaybackTranscoding",
        "playback",
    ),
    boolean("enablePlaybackRemuxing", "EnablePlaybackRemuxing", "playback"),
    boolean(
        "forceRemoteSourceTranscoding",
        "ForceRemoteSourceTranscoding",
        "playback",
    ),
    integer(
        "remoteClientBitrateLimit",
        "RemoteClientBitrateLimit",
        "playback",
        0,
        INT32_MAX,
    ),
    sync_play(),
    boolean("enableContentDownloading", "EnableContentDownloading", "offline"),
    boolean("enableMediaConversion", "EnableMediaConversion", "offline"),
    boolean("enableContentDeletion", "EnableContentDeletion", "management"),
    folders(
        "enableContentDeletionFromFolders",
        "EnableContentDeletionFromFolders",
        "management",
    ),
    boolean("enablePublicSharing", "EnablePublicSharing", "management"),
];

/// La description d'un droit, d'après sa clé ; rien : la clé n'est pas du contrat.
pub fn user_rights_field(key: &str) -> Option<&'static UserRightsField> {
    USER_RIGHTS_FIELDS.iter().find(|spec| spec.key == key)
}

/// Un refus et son code HTTP (`USER_RIGHTS_REFUSAL_STATUS`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UserRightsRefusal {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub code: crate::wire::FixedStr,
    pub status: u16,
}

const fn refusal(code: &'static str, status: u16) -> UserRightsRefusal {
    UserRightsRefusal { code, status }
}

/// Les refus (`{ error }`), liste FERMÉE.
pub const USER_RIGHTS_REFUSALS: [UserRightsRefusal; 7] = [
    refusal("unknown_user", 404),
    refusal("family_guest", 409),
    refusal("last_admin", 409),
    refusal("self_lockout", 409),
    refusal("invalid_value", 400),
    refusal("jellyfin_unreachable", 503),
    refusal("jellyfin_refused", 502),
];
