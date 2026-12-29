//! Ce qui n'existe qu'ENTRE les comptes d'un serveur Tentacle — la cloche des
//! notifications, les tickets de support, le partage, les statistiques — et,
//! en direct, la vérification différée des nouveautés (`features`). Le cœur
//! relaie le serveur (contrat gelé) ; les écrans n'ont ni HTTP ni règle.

mod door;
mod features;
pub mod notification_center;
pub mod notification_route;
pub mod notification_text;
pub mod notification_view;
pub mod notifications;
pub mod push_sync;
#[cfg(test)]
mod push_sync_tests;
pub mod screen_door;
#[cfg(test)]
mod screen_door_tests;
pub mod share;
pub mod share_gate;
pub mod share_view;
pub mod stats;
pub mod stats_view;
#[cfg(test)]
mod tests;
pub mod ticket_board;
pub mod tickets;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub use features::FEATURES;
use tickets::{Ticket, TicketMessage, TicketsPage};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum CommunityIntent {
    NotificationsList {
        #[serde(default)]
        #[ts(optional)]
        limit: Option<u32>,
    },
    NotificationsUnread,
    /// La cloche prête à afficher : rangée par période, `unreadOnly` le filtre « Non lues » ; `tzOffsetMinutes`
    /// le décalage de l'appareil (Paris l'été : 120).
    NotificationsCenter {
        #[serde(default)]
        #[ts(optional)]
        limit: Option<u32>,
        #[serde(default)]
        unread_only: bool,
        /// Quatre périodes (le centre du mobile) ; sinon deux (la cloche du web et du bureau).
        #[serde(default)]
        fine_periods: bool,
        #[serde(default)]
        tz_offset_minutes: f64,
        /// La langue d'un téléphone ou d'une tablette : chaque ligne dit si elle mène quelque part LÀ.
        #[serde(default)]
        #[ts(optional)]
        handheld: Option<String>,
    },
    /// `id` absent : toutes lues.
    NotificationsRead {
        #[serde(default)]
        #[ts(optional)]
        id: Option<String>,
    },
    /// L'accord avec le centre de notifications du système (`push_sync`) ; `presented` : `null` s'il n'a pas répondu.
    PushSync {
        presented: Option<Vec<push_sync::PresentedPush>>,
        returning: bool,
    },
    /// Une push reçue app ouverte.
    PushReceived {
        notification_id: String,
    },
    /// Une push touchée ou balayée : lue partout, même si elle vient de lancer l'app.
    PushSeen {
        notification_id: String,
    },
    /// Où joindre cet appareil ; `platform` : `ios` ou `android`. Insiste si l'app démarre.
    PushRegister {
        token: String,
        platform: String,
    },
    /// `ids` absent : toutes supprimées.
    NotificationsDelete {
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<String>>,
    },
    /// `all` : tous les tickets (administrateur) ; sinon les miens.
    TicketsList {
        #[serde(default)]
        all: bool,
        #[serde(default)]
        #[ts(optional)]
        status: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        page: Option<u32>,
        #[serde(default)]
        #[ts(optional)]
        limit: Option<u32>,
    },
    /// Le tableau des tickets (une colonne par statut), filtré par `search` ; `all` : celui de l'admin.
    TicketBoard {
        #[serde(default)]
        all: bool,
        #[serde(default)]
        search: String,
    },
    TicketDetail {
        id: String,
    },
    TicketCreate {
        subject: String,
        body: String,
        #[serde(default)]
        #[ts(optional)]
        category: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        media_item_id: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        media_item_name: Option<String>,
    },
    TicketReply {
        id: String,
        body: String,
    },
    TicketClose {
        id: String,
        reason: String,
    },
    TicketStatus {
        id: String,
        status: String,
    },
    TicketsDelete {
        ids: Vec<String>,
    },
    /// Le partage public se propose-t-il (`usePublicSharingAllowed`) : avec serveur, le droit de la
    /// session ET du compte ; en direct, non.
    ShareAccess,
    /// Mon lien (`likes` : les titres aimés ; sinon Ma liste).
    ShareMine {
        #[serde(default)]
        likes: bool,
    },
    ShareCreate {
        #[serde(default)]
        likes: bool,
    },
    ShareRevoke {
        #[serde(default)]
        likes: bool,
    },
    ShareView {
        token: String,
        lang: String,
    },
    ShareItem {
        token: String,
        item_id: String,
    },
    StatsShareMine,
    StatsShareSave {
        period: String,
        time_zone: String,
    },
    StatsShareRevoke,
    /// Mes statistiques de visionnage.
    Stats {
        period: String,
        lang: String,
        time_zone: String,
        #[serde(default)]
        refresh: bool,
        #[serde(default)]
        tz_offset_minutes: i32,
    },
    /// La page des statistiques d'un téléphone, composée : la réponse brute ne traverse pas.
    StatsSheet {
        period: String,
        lang: String,
        time_zone: String,
        #[serde(default)]
        tz_offset_minutes: i32,
    },
    /// Les règles de la page des statistiques (`statsTexts`, `statsRhythm`, `statsHeat`, `statsAxis`).
    #[serde(untagged)]
    Screen(screen_door::CommunityScreenIntent),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum CommunityAnswer {
    NotificationsList(#[ts(type = "unknown")] Value),
    NotificationsUnread(u32),
    NotificationsCenter(Box<notification_center::NotificationCenter>),
    NotificationsRead,
    PushSync(push_sync::PushSync),
    PushReceived,
    PushSeen,
    PushRegister,
    NotificationsDelete,
    TicketsList(Box<TicketsPage>),
    TicketBoard(Box<ticket_board::TicketBoard>),
    TicketDetail(Box<ticket_board::TicketView>),
    TicketCreate(Box<Ticket>),
    TicketReply(Box<TicketMessage>),
    TicketClose(Box<Ticket>),
    TicketStatus,
    TicketsDelete,
    ShareAccess(bool),
    ShareMine(#[ts(type = "unknown")] Value),
    ShareCreate(#[ts(type = "unknown")] Value),
    ShareRevoke,
    ShareView(Box<share_view::SharedView>),
    ShareItem(#[ts(type = "unknown")] Value),
    StatsShareMine(#[ts(type = "unknown")] Value),
    StatsShareSave(#[ts(type = "unknown")] Value),
    StatsShareRevoke,
    /// La réponse du serveur, telle quelle, et sa lecture (rythme, profil, grille, frise).
    Stats {
        #[ts(type = "unknown")]
        stats: Value,
        insight: Box<stats_view::StatsInsight>,
        /// La page prête à afficher, dans la langue demandée.
        page: Box<stats_view::page::StatsPage>,
    },
    StatsSheet(Box<stats_view::sheet::StatsSheet>),
    #[serde(untagged)]
    Screen(screen_door::CommunityScreenAnswer),
}

/// Ce que ce domaine dit de lui-même.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum CommunityEvent {
    /// Plus aucun compte sur cet appareil : il cesse de recevoir les notifications de celui qu'on a quitté, et retire les siennes.
    PushesLeft,
}

pub use door::handle;
