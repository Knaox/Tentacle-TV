//! L'ACCÈS DU COMPTE : désactivé, ou hors de ses plages horaires. Jellyfin
//! fait foi (sa politique du compte) ; avec un serveur Tentacle c'est lui qui
//! juge et annonce ; en direct, la même règle lit la politique que Jellyfin
//! rend au compte lui-même (`/Users/Me`). `held` : l'état du compte de la session, tenu ;
//! `page` : ce que sa page montre.

mod contract;
mod door;
pub mod held;
mod page;
mod rule;
#[cfg(test)]
mod tests;
mod view;

pub use contract::{
    ACCOUNT_ACCESS_AUTH_ERROR, ACCOUNT_ACCESS_CLOSE_CODE, ACCOUNT_ACCESS_ERROR, ACCOUNT_ACCESS_ROUTE,
    ACCOUNT_CONNECT_REFUSAL_STATUS, ACCOUNT_CONNECT_REFUSALS, AccountAccessState, AccountConnectRefusalBody,
    account_access_refusal_of, account_connect_refusal_of, is_blocked_account_access,
};
pub use door::{AccessAnswer, AccessIntent, AccessReading, ZoneSpec, handle_access};
pub use held::AccountAccessPage;
pub use page::{AccountAccessAction, AccountAccessPageView};
pub use rule::{
    AccountAccessPolicy, WEEKDAY_NAMES, Zone, account_access_of, is_within_schedules, next_schedule_change,
    next_schedule_opening, reached_login_attempts, same_account_access, schedule_covers_weekday,
};
pub use view::{
    ACCESS_DAY_ORDER, AccountAccessView, Reopening, ScheduleLine, account_access_view, reopening_of, schedule_lines,
};
