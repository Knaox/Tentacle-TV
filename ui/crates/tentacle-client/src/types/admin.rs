//! Domaine `admin` : la vue d'ensemble de l'administration, ses sections, ses appels.

pub use tentacle_core::admin::activity::{
    AdminAccountsSummary, AdminActivity, AdminDownloadsSummary, AdminInvitesSummary, AdminPluginsSummary,
    AdminServiceHealth, AdminServicesHealth, AdminSessionsSummary,
};
pub use tentacle_core::admin::attention::advice::JellyfinAdvice;
pub use tentacle_core::admin::attention::{AdminAttention, BlockingEntry, RecommendationEntry};
pub use tentacle_core::admin::call::CallMethod as AdminCallMethod;
pub use tentacle_core::admin::overview::AdminOverview;
pub use tentacle_core::admin::remote::is_private_ipv4;
pub use tentacle_core::admin::remote::plan::{
    PortPlanInput, PortRule, RemotePlanInput, RemotePlanView, SuggestedPublicUrls, plan_ports,
};
pub use tentacle_core::admin::remote::{RemoteServiceVerdict, RemoteVerdict};
pub use tentacle_core::admin::sections::AdminSection;
pub use tentacle_core::admin::server_update::ServerUpdateStatus;
pub use tentacle_core::admin::server_update::commands::ServerUpdateCommands;
pub use tentacle_core::admin::sessions::{AdminSessionView, AdminSessionsView, NowPlayingTitle};
pub use tentacle_core::admin::{AdminAnswer, AdminIntent};
// ── admin : les réglages de la Famille pour tout le serveur, les invitations.
pub use tentacle_core::admin::family_settings::{
    AccessRow as AdminFamilyAccessRow, FamilyFeature as AdminFamilyFeature, FamilyLevel as AdminFamilyLevel,
    FamilySettings as AdminFamilySettings, LaunchSettings as AdminFamilyLaunch,
    ProfilesLimit as AdminFamilyProfilesLimit,
};
pub use tentacle_core::admin::invites::{
    InviteCard as AdminInviteCard, InviteStatus as AdminInviteStatus, InviteUsage as AdminInviteUsage,
    InvitesView as AdminInvitesView,
};
pub use tentacle_core::admin::invites_page::{
    INVITE_EXPIRY_HOURS_LIMIT, INVITE_MAX_USES_LIMIT, InviteCreated as AdminInviteCreated,
    InviteDraft as AdminInviteDraft, InviteDraftResult as AdminInviteDraftResult, InviteLine as AdminInviteLine,
    InviteRow as AdminInviteRow, InvitesPage as AdminInvitesPage,
};
// ── admin : la fiche d'un compte (droits relus, résumés), « voir en tant que ».
pub use tentacle_core::accounts::user_rights::{SYNC_PLAY_ACCESS, USER_RIGHTS_FIELDS};
pub use tentacle_core::admin::bandwidth::{BandwidthView as AdminBandwidth, CapDraft as AdminCapDraft};
pub use tentacle_core::admin::compat_view::{
    CompatView as AdminCompatView, Group as AdminCompatGroup, Installed as AdminCompatInstalled,
    Latest as AdminCompatLatest, Row as AdminCompatRow, Text as AdminCompatText, Verdict as AdminCompatVerdict,
};
pub use tentacle_core::admin::database::{CopyCommand as AdminCopyCommand, MigrationView as AdminMigrationCard};
pub use tentacle_core::admin::links::{LinkCheckVerdict, LinkEndpointShown, LinkEndpointVerdict};
pub use tentacle_core::admin::metadata::{
    CountryOption as AdminCountryOption, FanoutView as AdminRecoFanoutView, MetadataAction as AdminMetadataAction,
    MetadataNotice as AdminMetadataNotice, MetadataPage as AdminMetadataPage, RegionPlatform as AdminRegionPlatform,
    RegionPreview as AdminRegionPreview, TmdbKeyState as AdminTmdbKeyState, TrailerSource as AdminTrailerSource,
    TrailersView as AdminTrailersView, filter_country_options as admin_filter_countries,
};
pub use tentacle_core::admin::services_page::{
    JellyfinConnection as AdminJellyfinConnection, ServiceTile as AdminServiceTile, ServicesPage as AdminServicesPage,
    is_http_url as admin_is_http_url,
};
pub use tentacle_core::admin::session_rules::app::SessionApp as AdminSessionApp;
pub use tentacle_core::admin::session_rules::explain::{
    PlaybackExplanation as AdminPlaybackExplanation, ReasonLine as AdminReasonLine,
};
pub use tentacle_core::admin::session_rules::feedback::{
    ButtonStatus as AdminButtonStatus, CommandKind as AdminCommandKind, Feedback as AdminFeedback,
    FeedbackPhase as AdminFeedbackPhase, TargetState as AdminTargetState, button_status as admin_button_status,
};
pub use tentacle_core::admin::session_rules::format::{
    format_clock as admin_format_clock, humanize_reason as admin_humanize_reason,
    live_position_ticks as admin_live_position_ticks,
};
pub use tentacle_core::admin::sessions::NowPlayingTitle as AdminNowPlayingTitle;
pub use tentacle_core::admin::sessions_page::{
    GroupCard as AdminGroupCard, GroupMember as AdminGroupMember, IdleSession as AdminIdleSession,
    SessionAction as AdminSessionAction, SessionActionResult as AdminSessionActionResult,
    SessionCard as AdminSessionCard, SessionsPage as AdminSessionsPage,
};
/// Les règles pures de la fiche d'un compte : rubriques « Famille » et « Musique · Octave », débits.
pub use tentacle_core::admin::user_sheet::summary::{
    SummaryPart as AdminRightsSummaryPart, bits_from_mbps as rights_bits_from_mbps,
    mbps_from_bits as rights_mbps_from_bits,
};
pub use tentacle_core::admin::user_sheet::{
    NamedLibrary as AdminNamedLibrary, RatingChoice as AdminRatingChoice, RightsGroupView as AdminRightsGroupView,
    RightsRefusal as AdminRightsRefusal, RightsWrite as AdminRightsWrite, UserSheetView as AdminUserSheet,
};
pub use tentacle_core::admin::user_sheet::{family_group as user_family_rights, octave_group as user_octave_rights};
pub use tentacle_core::admin::users_list::DateWords as AdminDateWords;
/// Les dates d'un rapport d'administration (la dernière passe d'une tâche de Jellyfin).
pub use tentacle_core::admin::users_list::medium_date_time as admin_medium_date_time;
pub use tentacle_core::admin::users_list::{
    AdminUserEntry, AdminUsersRoster, DeviceLine as AdminUserDeviceLine, FilterCounts as AdminUserFilterCounts,
    UserFilter as AdminUserFilter, UserRow as AdminUserRow, UserSort as AdminUserSort, UsersQuery as AdminUsersQuery,
    UsersSummary as AdminUsersSummary, UsersView as AdminUsersView,
};
pub use tentacle_core::family::iso_date::js_date_parse as iso_date_ms;
pub use tentacle_core::session::impersonation::ImpersonationState;
