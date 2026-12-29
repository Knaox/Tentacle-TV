//! L'ADMINISTRATION — les modèles que lit le tableau de bord du serveur :
//! « À régler » et « Recommandations » (`attention`), les réglages conseillés
//! de Jellyfin (`attention::advice`, aussi lus par l'assistant), la carte
//! « Serveur Tentacle » (`server_update`), le verdict de l'accès à distance
//! (`remote`). Règles pures, portées à l'identique de `packages/shared`
//! (parité sur `core/parity/admin/`) ; les lectures du serveur passent par
//! `dashboard` (le serveur seulement : l'administration n'existe pas en direct).

pub mod activity;
#[cfg(test)]
mod activity_tests;
pub mod attention;
pub mod bandwidth;
pub mod call;
pub mod compat_view;
pub mod database;
pub mod family_settings;
#[cfg(test)]
mod family_settings_tests;
mod handle;
pub mod invites;
pub mod invites_page;
pub mod links;
#[cfg(test)]
mod links_tests;
mod links_types;
pub mod live;
pub mod metadata;
pub mod overview;
#[cfg(test)]
mod overview_tests;
pub mod remote;
pub mod screen_answers;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod sections;
pub mod server_update;
pub mod services_page;
#[cfg(test)]
mod services_page_tests;
pub mod session_rules;
pub mod sessions;
pub mod sessions_page;
#[cfg(test)]
mod sessions_tests;
pub mod urls;
pub mod user_sheet;
pub mod users_list;

pub use handle::handle;
pub use live::AdminEvent;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use attention::advice::{AdviceLocale, JellyfinAdvice, SetupCheck};
use attention::{AdminAttention, AttentionSources};
use remote::{RemoteCheckReport, RemoteVerdict};
use screen_door::{AdminScreenAnswer, AdminScreenIntent};
use server_update::commands::{ServerInstall, ServerUpdateCommands};
use server_update::{ServerUpdateInput, ServerUpdateVerdict};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum AdminIntent {
    /// Ce qui demande l'attention, d'après des lectures déjà résumées.
    #[serde(rename = "attention")]
    Attention {
        #[serde(flatten)]
        sources: AttentionSources,
    },
    /// Les réglages conseillés d'un Jellyfin déjà configuré.
    #[serde(rename = "jellyfinAdvice")]
    JellyfinAdvice {
        checks: Vec<SetupCheck>,
        locale: AdviceLocale,
    },
    /// Ce que la carte « Serveur Tentacle » dit de la version en service.
    #[serde(rename = "serverUpdate")]
    ServerUpdate {
        #[serde(flatten)]
        input: ServerUpdateInput,
    },
    /// La commande de mise à jour à copier ; `null` : aucune (hors conteneur, Store).
    #[serde(rename = "updateCommands")]
    UpdateCommands {
        install: ServerInstall,
        #[serde(default)]
        latest: Option<String>,
    },
    /// La vue d'ensemble : les routes du serveur lues, puis jugées (serveur seulement).
    #[serde(rename = "overview")]
    Overview,
    /// Un appel d'une page d'administration (routes bornées, `call::ADMIN_PREFIXES`).
    #[serde(rename = "call")]
    Call {
        method: call::CallMethod,
        path: String,
        #[serde(default)]
        #[ts(type = "unknown")]
        body: Option<serde_json::Value>,
    },
    /// Les tuiles d'activité de la vue d'ensemble (santé, sessions, tickets, extensions, comptes…).
    #[serde(rename = "activity")]
    Activity,
    /// Les sessions en direct, habillées (diffusion, titre, écoute).
    #[serde(rename = "sessions")]
    Sessions,
    /// Les sections du rail, d'après ce que le serveur déclare.
    #[serde(rename = "sections")]
    Sections,
    /// La section « Accès à distance » : ports à rediriger, joignabilité, adresses proposées, verdict.
    #[serde(rename = "remotePlan")]
    RemotePlan {
        #[serde(flatten)]
        input: Box<remote::plan::RemotePlanInput>,
    },
    /// Le verdict du test d'ouverture.
    #[serde(rename = "remoteVerdict")]
    RemoteVerdict {
        #[serde(default)]
        report: Option<RemoteCheckReport>,
        #[serde(default, rename = "routerWanIp")]
        router_wan_ip: Option<String>,
    },
    /// Admin › Famille : ce que les comptes peuvent faire, « Qui regarde ? » à l'ouverture.
    #[serde(rename = "familySettings")]
    FamilySettings,
    /// Met une fonction de la Famille à une position (le défaut d'abord, l'interrupteur ensuite).
    #[serde(rename = "familyAccessSet")]
    FamilyAccessSet {
        feature: family_settings::FamilyFeature,
        level: family_settings::FamilyLevel,
    },
    /// Enregistre « Qui regarde ? » à l'ouverture.
    #[serde(rename = "familyLaunchSet")]
    FamilyLaunchSet {
        enabled: bool,
        platforms: Vec<(String, bool)>,
    },
    /// Les profils d'une famille, au plus (capacité `family.profilesLimit`).
    #[serde(rename = "familyMaxProfilesSet")]
    FamilyMaxProfilesSet { value: i64 },
    /// Admin › Invitations : la liste, le statut de chacune, son lien.
    #[serde(rename = "invites")]
    Invites,
    /// Admin › Utilisateurs : la fiche d'un compte, ses droits relus et résumés.
    #[serde(rename = "userSheet")]
    UserSheet {
        #[serde(rename = "userId")]
        user_id: String,
    },
    /// Écrit un correctif des droits (après confirmation s'il engage) ; la fiche relue.
    #[serde(rename = "userRightsWrite")]
    UserRightsWrite {
        #[serde(rename = "userId")]
        user_id: String,
        #[ts(type = "Record<string, unknown>")]
        patch: serde_json::Map<String, serde_json::Value>,
        #[serde(default)]
        confirmed: bool,
    },
    /// « Voir en tant que » : la session devient celle du compte (jeton court du serveur).
    #[serde(rename = "impersonate")]
    Impersonate {
        #[serde(rename = "userId")]
        user_id: String,
    },
    /// Quitte « voir en tant que » : la session de l'administrateur revient.
    #[serde(rename = "impersonationStop")]
    ImpersonationStop,
    /// Le mode « voir en tant que » en cours, ou `null`.
    #[serde(rename = "impersonationState")]
    ImpersonationState,
    /// Admin › Téléchargements : le plafond de débit et les adresses locales.
    #[serde(rename = "bandwidth")]
    Bandwidth,
    /// Enregistre le plafond (validé ici, relu après).
    #[serde(rename = "bandwidthSave")]
    BandwidthSave {
        external: bandwidth::CapDraft,
        internal: bandwidth::CapDraft,
        #[serde(rename = "internalIps")]
        internal_ips: Vec<String>,
    },
    /// Une adresse IP ou une plage IPv4 est-elle recevable ?
    #[serde(rename = "bandwidthIpCheck")]
    BandwidthIpCheck { entry: String },
    /// Admin › Système : la base venue de MariaDB, son guide de retrait (`null` : rien à dire).
    #[serde(rename = "databaseMigration")]
    DatabaseMigration,
    /// « Migrer à nouveau » : le serveur redémarre et recopie MariaDB.
    #[serde(rename = "remigrate")]
    Remigrate,
    /// La zone de danger : réinitialise le serveur, seulement après le mot tapé.
    #[serde(rename = "resetServer")]
    ResetServer { typed: String, expected: String },
    /// Admin › Jellyfin › Compatibilité : les deux colonnes, le tableau, le référentiel.
    #[serde(rename = "compatView")]
    CompatView {
        /// « Revérifier » : le serveur relit le référentiel publié et GitHub.
        refresh: bool,
        locale: String,
        #[serde(rename = "tzOffsetMinutes")]
        tz_offset_minutes: i32,
    },
    /// Admin › Jellyfin, le haut de la page : les quatre cartes d'état, la connexion et sa clé.
    #[serde(rename = "servicesPage")]
    ServicesPage {
        /// « Revérifier » : le serveur refait son verdict sur la clé (il le garde cinq minutes).
        refresh: bool,
    },
    /// Admin › Invitations, la page : cartes rangées, compteurs, ce que dit chaque carte.
    #[serde(rename = "invitesPage")]
    InvitesPage {
        locale: String,
        #[serde(rename = "tzOffsetMinutes")]
        tz_offset_minutes: i32,
    },
    /// Le brouillon de « Nouvelle invitation » : la demande ou ses erreurs, l'échéance.
    #[serde(rename = "inviteDraft")]
    InviteDraft {
        draft: invites_page::InviteDraft,
        locale: String,
        #[serde(rename = "tzOffsetMinutes")]
        tz_offset_minutes: i32,
    },
    /// Crée une invitation (bornes revérifiées par le serveur).
    #[serde(rename = "inviteCreate")]
    InviteCreate {
        #[serde(rename = "maxUses")]
        max_uses: u32,
        #[serde(rename = "expiresInHours")]
        expires_in_hours: u32,
        locale: String,
        #[serde(rename = "tzOffsetMinutes")]
        tz_offset_minutes: i32,
    },
    /// Admin › Métadonnées : la clé TMDB, les pays des plateformes, les bandes-annonces.
    #[serde(rename = "metadataPage")]
    MetadataPage { locale: String },
    /// Un geste de la page Métadonnées ; rend l'avis à dire.
    #[serde(rename = "metadataAction")]
    MetadataAction { action: metadata::MetadataAction },
    /// L'indice sur la forme d'une clé TMDB tapée (`v4-token`, `format`).
    #[serde(rename = "tmdbKeyHint")]
    TmdbKeyHint { key: String },
    /// L'aperçu d'un pays : ses premières plateformes (code de deux lettres majuscules).
    #[serde(rename = "regionPreview")]
    RegionPreview { region: String },
    /// Admin › Sessions en direct : l'instantané habillé pour la page.
    #[serde(rename = "sessionsPage")]
    SessionsPage { locale: String },
    /// Un geste du tableau de bord des sessions (pause, arrêt, message…).
    #[serde(rename = "sessionAction")]
    SessionAction { action: sessions_page::SessionAction },
    /// Admin › Utilisateurs : les comptes et les appareils jumelés, relus.
    #[serde(rename = "usersRoster")]
    UsersRoster,
    /// La liste des comptes d'après une relève : recherche, filtre, tri, compteurs.
    #[serde(rename = "usersView")]
    UsersView {
        roster: Box<users_list::AdminUsersRoster>,
        query: users_list::UsersQuery,
    },
    /// Les règles que les pages rejouent en dessinant (`countrySearch`, `livePositions`, `accountFamily`…).
    #[serde(untagged)]
    Screen(AdminScreenIntent),
    /// Les séances en cours, tenues (`liveFollow`, `liveLeave`, `liveAct`).
    #[serde(untagged)]
    Live(live::AdminLiveIntent),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum AdminAnswer {
    #[serde(rename = "attention")]
    Attention(AdminAttention),
    #[serde(rename = "jellyfinAdvice")]
    JellyfinAdvice(Vec<JellyfinAdvice>),
    #[serde(rename = "serverUpdate")]
    ServerUpdate(ServerUpdateVerdict),
    #[serde(rename = "updateCommands")]
    UpdateCommands(Option<ServerUpdateCommands>),
    #[serde(rename = "remoteVerdict")]
    RemoteVerdict(RemoteVerdict),
    #[serde(rename = "remotePlan")]
    RemotePlan(remote::plan::RemotePlanView),
    #[serde(rename = "overview")]
    Overview(Box<overview::AdminOverview>),
    #[serde(rename = "sections")]
    Sections(Vec<sections::AdminSection>),
    #[serde(rename = "sessions")]
    Sessions(sessions::AdminSessionsView),
    #[serde(rename = "activity")]
    Activity(Box<activity::AdminActivity>),
    #[serde(rename = "call")]
    Call(#[ts(type = "unknown")] serde_json::Value),
    #[serde(rename = "familySettings")]
    FamilySettings(family_settings::FamilySettings),
    #[serde(rename = "familyAccessSet")]
    FamilyAccessSet(family_settings::FamilySettings),
    #[serde(rename = "familyLaunchSet")]
    FamilyLaunchSet(family_settings::FamilySettings),
    #[serde(rename = "familyMaxProfilesSet")]
    FamilyMaxProfilesSet(family_settings::FamilySettings),
    #[serde(rename = "invites")]
    Invites(invites::InvitesView),
    #[serde(rename = "userSheet")]
    UserSheet(Box<user_sheet::UserSheetView>),
    #[serde(rename = "userRightsWrite")]
    UserRightsWrite(Box<user_sheet::RightsWrite>),
    #[serde(rename = "impersonate")]
    Impersonate(crate::session::SessionView),
    #[serde(rename = "impersonationStop")]
    ImpersonationStop(crate::session::SessionView),
    #[serde(rename = "impersonationState")]
    ImpersonationState(Option<crate::session::impersonation::ImpersonationState>),
    #[serde(rename = "bandwidth")]
    Bandwidth(bandwidth::BandwidthView),
    #[serde(rename = "bandwidthSave")]
    BandwidthSave(bandwidth::BandwidthView),
    #[serde(rename = "bandwidthIpCheck")]
    BandwidthIpCheck(bool),
    #[serde(rename = "databaseMigration")]
    DatabaseMigration(Option<Box<database::MigrationView>>),
    #[serde(rename = "remigrate")]
    Remigrate,
    #[serde(rename = "resetServer")]
    ResetServer,
    #[serde(rename = "usersRoster")]
    UsersRoster(Box<users_list::AdminUsersRoster>),
    #[serde(rename = "sessionsPage")]
    SessionsPage(Box<sessions_page::SessionsPage>),
    #[serde(rename = "metadataPage")]
    MetadataPage(Box<metadata::MetadataPage>),
    #[serde(rename = "invitesPage")]
    InvitesPage(Box<invites_page::InvitesPage>),
    #[serde(rename = "servicesPage")]
    ServicesPage(Box<services_page::ServicesPage>),
    #[serde(rename = "compatView")]
    CompatView(Box<compat_view::CompatView>),
    #[serde(rename = "inviteDraft")]
    InviteDraft(invites_page::InviteDraftResult),
    #[serde(rename = "inviteCreate")]
    InviteCreate(invites_page::InviteCreated),
    #[serde(rename = "metadataAction")]
    MetadataAction(Option<metadata::MetadataNotice>),
    #[serde(rename = "tmdbKeyHint")]
    TmdbKeyHint(Option<String>),
    #[serde(rename = "regionPreview")]
    RegionPreview(metadata::RegionPreview),
    #[serde(rename = "sessionAction")]
    SessionAction(sessions_page::SessionActionResult),
    #[serde(rename = "usersView")]
    UsersView(Box<users_list::UsersView>),
    #[serde(untagged)]
    Screen(Box<AdminScreenAnswer>),
    #[serde(untagged)]
    Live(live::AdminLiveAnswer),
}
