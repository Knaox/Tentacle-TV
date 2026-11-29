//! Les droits d'un compte — les ROUTES. Pendant de `userRightsRoutes.ts` : une
//! seule table, dont le serveur tire ses chemins et l'administration ses URL.
//! Toutes exigent une session PERSONNELLE d'administrateur.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::door::Refusal;
use crate::family::routes::encode_uri_component;

/// Un paramètre de chemin manque : une faute de programmation, dite plutôt
/// que d'appeler `/undefined` (le TypeScript lève).
pub const REFUSAL_PATH_PARAM_MISSING: &str = "user_rights_path_param_missing";
pub const REFUSAL_ROUTE_UNKNOWN: &str = "user_rights_route_unknown";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsRateLimit {
    pub max: u32,
    pub window_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRightsRoute {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub name: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub method: crate::wire::FixedStr,
    /// Chemin complet ; les paramètres en `:nom`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub path: crate::wire::FixedStr,
    /// Borne par adresse IP ; absente : la borne générale du serveur.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rate_limit: Option<UserRightsRateLimit>,
}

pub const USER_RIGHTS_ROUTES: [UserRightsRoute; 3] = [
    UserRightsRoute {
        name: "options",
        method: "GET",
        path: "/api/admin/users/rights/options",
        rate_limit: None,
    },
    UserRightsRoute {
        name: "read",
        method: "GET",
        path: "/api/admin/users/:userId/rights",
        rate_limit: None,
    },
    UserRightsRoute {
        name: "update",
        method: "PATCH",
        path: "/api/admin/users/:userId/rights",
        rate_limit: Some(UserRightsRateLimit {
            max: 60,
            window_ms: 60_000,
        }),
    },
];

/// Le chemin d'une route, paramètres remplis (encodés).
pub fn user_rights_path(name: &str, params: &BTreeMap<String, String>) -> Result<String, Refusal> {
    let route = USER_RIGHTS_ROUTES
        .iter()
        .find(|route| route.name == name)
        .ok_or(Refusal(REFUSAL_ROUTE_UNKNOWN))?;
    let mut path = String::with_capacity(route.path.len());
    let mut rest = route.path;
    while let Some(at) = rest.find(':') {
        path.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let end = after.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(after.len());
        let value = params.get(&after[..end]).filter(|value| !value.is_empty());
        path.push_str(&encode_uri_component(value.ok_or(Refusal(REFUSAL_PATH_PARAM_MISSING))?));
        rest = &after[end..];
    }
    path.push_str(rest);
    Ok(path)
}
