//! LES DROITS D'UN COMPTE — ce que l'administration règle dans la `UserPolicy`
//! Jellyfin d'un compte : le contrat (liste FERMÉE clé → champ Jellyfin), les
//! routes, et la validation stricte d'un correctif. Règles du serveur ET de
//! l'administration (web, bureau) ; Jellyfin reste la source unique.

mod checks;
mod contract;
mod door;
mod patch;
mod routes;
#[cfg(test)]
mod tests;

pub use checks::{
    LocalMoment, UserRightsLibrary, UserRightsOptions, UserRightsRating, patch_against_options, schedules_allow_at,
    self_lockout_keys,
};
pub use contract::{
    ACCESS_SCHEDULE_DAYS, SYNC_PLAY_ACCESS, UNRATED_ITEM_TYPES, USER_RIGHTS_FIELDS, USER_RIGHTS_GROUPS,
    USER_RIGHTS_REFUSALS, UserRightsField, UserRightsKind, UserRightsRefusal, user_rights_field,
};
pub use door::{UserRightsAnswer, UserRightsCatalog, UserRightsIntent, handle_user_rights};
pub use patch::{
    PatchParse, USER_RIGHTS_LIST_MAX, USER_RIGHTS_TAG_MAX, normalize_jellyfin_id, parse_user_rights_patch,
};
pub use routes::{
    REFUSAL_PATH_PARAM_MISSING, REFUSAL_ROUTE_UNKNOWN, USER_RIGHTS_ROUTES, UserRightsRateLimit, UserRightsRoute,
    user_rights_path,
};
