//! Domaine `community` : notifications, tickets, partage, statistiques (serveur).

pub use tentacle_core::community::notification_center::{NotificationCenter, NotificationGroup, NotificationRow};
pub use tentacle_core::community::notification_text::{NotificationParam, NotificationTitle};
pub use tentacle_core::community::notification_view::{
    NotificationAgo, NotificationPeriod, NotificationStateMeta, NotificationVisual,
};
pub use tentacle_core::community::share_view::{SharedItem as SharedListItemView, SharedView};
pub use tentacle_core::community::stats_view::StatsInsight;
pub use tentacle_core::community::stats_view::format::{
    HeroFigure as StatsHeroFigure, StatsLocale, format_percent as stats_percent, format_watch_time as stats_watch_time,
};
pub use tentacle_core::community::stats_view::frieze;
// Le rythme (« Quand regardez-vous ? ») : la lecture de la grille et ses niveaux de chaleur.
pub use tentacle_core::community::stats_view::page::{
    BadgeRow as StatsBadgeRow, ShareRow as StatsShareRow, StatsCounts, StatsPage, TitleRow as StatsTitleRow,
};
pub use tentacle_core::community::stats_view::rhythm::{
    Axis as StatsAxis, RhythmInsight, analyze_rhythm, heat_level, nice_axis,
};
pub use tentacle_core::community::ticket_board::{TicketBoard, TicketCard, TicketColumn, TicketView};
pub use tentacle_core::community::tickets::{Ticket as SupportTicket, TicketMessage, TicketsPage};
pub use tentacle_core::community::{CommunityAnswer, CommunityIntent};
