//! La table des ROUTES de la Famille — pendant de `FAMILY_ROUTES`
//! (`familyRoutes.ts`), dans l'ordre du contrat. ⚠️ Le contrat réseau du
//! serveur est GELÉ : un chemin, un appelant ou une borne ne change ici que si
//! le TypeScript d'origine a changé — la parité (`routes.cases.json`) compare
//! la table ENTIÈRE.

use super::{FamilyRouteSpec, RateLimit};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 3_600_000;

const fn route(
    name: &'static str,
    method: &'static str,
    path: &'static str,
    callers: &'static [&'static str],
    rate_limit: Option<(i64, i64)>,
) -> FamilyRouteSpec {
    let rate_limit = match rate_limit {
        Some((max, window_ms)) => Some(RateLimit { max, window_ms }),
        None => None,
    };
    FamilyRouteSpec {
        name,
        method,
        path,
        callers,
        rate_limit,
    }
}

pub const FAMILY_ROUTES: [FamilyRouteSpec; 40] = [
    route(
        "overview",
        "GET",
        "/api/family",
        &["personal", "ownerProfile", "memberProfile"],
        None,
    ),
    route("dissolve", "DELETE", "/api/family", &["personal"], Some((5, HOUR))),
    route(
        "setOwnPin",
        "PUT",
        "/api/family/pin",
        &["personal", "tvProfile"],
        Some((10, MINUTE)),
    ),
    route(
        "createGuest",
        "POST",
        "/api/family/guests",
        &["personal", "ownerProfile", "memberProfile"],
        Some((10, HOUR)),
    ),
    route(
        "deleteGuest",
        "DELETE",
        "/api/family/guests/:userId",
        &["personal", "ownerProfile", "memberProfile"],
        None,
    ),
    route(
        "setGuestRights",
        "PUT",
        "/api/family/guests/:userId/rights",
        &["personal", "ownerProfile", "memberProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "setGuestPin",
        "PUT",
        "/api/family/guests/:userId/pin",
        &["personal", "ownerProfile", "memberProfile"],
        Some((10, MINUTE)),
    ),
    route(
        "setGuestPhoto",
        "PUT",
        "/api/family/guests/:userId/photo",
        &["personal", "ownerProfile", "memberProfile"],
        Some((20, MINUTE)),
    ),
    route(
        "setGuestParental",
        "PUT",
        "/api/family/guests/:userId/parental",
        &["personal", "ownerProfile", "memberProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "parentalOptions",
        "GET",
        "/api/family/parental/options",
        &["personal", "ownerProfile", "memberProfile"],
        None,
    ),
    route(
        "removeMember",
        "DELETE",
        "/api/family/members/:userId",
        &["personal", "ownerProfile"],
        None,
    ),
    route(
        "setMemberRights",
        "PUT",
        "/api/family/members/:userId/rights",
        &["personal", "ownerProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "setMemberRole",
        "PUT",
        "/api/family/members/:userId/role",
        &["personal", "ownerProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "setMemberParental",
        "PUT",
        "/api/family/members/:userId/parental",
        &["personal", "ownerProfile", "memberProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "profileLibraries",
        "GET",
        "/api/family/profiles/:userId/libraries",
        &["personal", "ownerProfile", "memberProfile"],
        Some((60, MINUTE)),
    ),
    route(
        "setProfileLibraries",
        "PUT",
        "/api/family/profiles/:userId/libraries",
        &["personal", "ownerProfile", "memberProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "resetPrompts",
        "POST",
        "/api/family/profiles/:userId/prompts/reset",
        &["personal", "ownerProfile", "memberProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "candidates",
        "GET",
        "/api/family/candidates",
        &["personal", "ownerProfile"],
        Some((30, MINUTE)),
    ),
    route(
        "invite",
        "POST",
        "/api/family/invitations",
        &["personal", "ownerProfile"],
        Some((20, HOUR)),
    ),
    route(
        "cancelInvite",
        "POST",
        "/api/family/invitations/cancel",
        &["personal", "ownerProfile"],
        None,
    ),
    route(
        "acceptInvite",
        "POST",
        "/api/family/invitations/accept",
        &["personal"],
        None,
    ),
    route(
        "declineInvite",
        "POST",
        "/api/family/invitations/decline",
        &["personal"],
        None,
    ),
    route(
        "snoozeInvite",
        "POST",
        "/api/family/invitations/snooze",
        &["personal"],
        None,
    ),
    route(
        "leave",
        "POST",
        "/api/family/memberships/:familyId/leave",
        &["personal"],
        None,
    ),
    route(
        "tvEnroll",
        "POST",
        "/api/family/tv/enroll",
        &["tvLegacy", "tvPairing"],
        Some((10, HOUR)),
    ),
    route("tvProfiles", "GET", "/api/family/tv/profiles", &["tvPairing"], None),
    route(
        "tvOpenSession",
        "POST",
        "/api/family/tv/sessions",
        &["tvPairing"],
        Some((30, MINUTE)),
    ),
    route(
        "tvManageUnlock",
        "POST",
        "/api/family/tv/manage/unlock",
        &["tvProfile", "desktopProfile"],
        Some((20, MINUTE)),
    ),
    route(
        "pickerProfiles",
        "GET",
        "/api/family/picker/profiles",
        &["personal"],
        None,
    ),
    route(
        "pickProfile",
        "POST",
        "/api/family/picker/sessions",
        &["personal"],
        Some((30, MINUTE)),
    ),
    route(
        "pickerPreference",
        "GET",
        "/api/family/picker/preference",
        &["personal"],
        None,
    ),
    route(
        "setPickerPreference",
        "PUT",
        "/api/family/picker/preference",
        &["personal"],
        Some((30, MINUTE)),
    ),
    route("adminSwitches", "GET", "/api/admin/family", &["admin"], None),
    route("adminSetSwitches", "PUT", "/api/admin/family", &["admin"], None),
    route("adminLaunchPolicy", "GET", "/api/admin/family/picker", &["admin"], None),
    route(
        "adminSetLaunchPolicy",
        "PUT",
        "/api/admin/family/picker",
        &["admin"],
        Some((30, MINUTE)),
    ),
    route(
        "adminCreationDefaults",
        "GET",
        "/api/admin/family/creation",
        &["admin"],
        None,
    ),
    route(
        "adminSetCreationDefaults",
        "PUT",
        "/api/admin/family/creation",
        &["admin"],
        Some((30, MINUTE)),
    ),
    route(
        "adminAccountRights",
        "GET",
        "/api/admin/family/accounts/:userId",
        &["admin"],
        None,
    ),
    route(
        "adminSetAccountRights",
        "PUT",
        "/api/admin/family/accounts/:userId",
        &["admin"],
        Some((60, MINUTE)),
    ),
];
