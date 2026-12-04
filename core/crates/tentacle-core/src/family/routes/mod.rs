//! La Famille — les ROUTES et qui peut les appeler. Pendant de
//! `familyRoutes.ts` : une seule table, dont les clients tirent leurs URL.
//!
//! L'acteur se déduit TOUJOURS du jeton, jamais d'un identifiant du corps ou
//! de la query. Aucune route ne prend d'identifiant de famille pour AGIR — sauf
//! celles de l'administration (1.50.0, `family.adminFamilies` : `adminFamilies`…).

mod table;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use table::FAMILY_ROUTES;

/// Borne par adresse IP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RateLimit {
    #[ts(type = "number")]
    pub max: i64,
    #[ts(type = "number")]
    pub window_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyRouteSpec {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub name: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub method: crate::wire::FixedStr,
    /// Chemin complet ; les paramètres en `:nom`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub path: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub callers: &'static [&'static str],
    /// Absente : la borne générale du serveur.
    pub rate_limit: Option<RateLimit>,
}

/// La route de ce nom, si le contrat la connaît.
pub fn family_route(name: &str) -> Option<&'static FamilyRouteSpec> {
    FAMILY_ROUTES.iter().find(|route| route.name == name)
}

/// `encodeURIComponent` : tout sauf `A-Z a-z 0-9 - _ . ! ~ * ' ( )`, en UTF-8.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Le chemin d'une route, paramètres remplis (encodés). Une route inconnue,
/// un paramètre manquant ou vide : rien — on n'appelle jamais `/undefined`.
pub fn family_path(name: &str, params: &[(&str, &str)]) -> Option<String> {
    let template = family_route(name)?.path;
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find(':') {
        let after = &rest[at + 1..];
        let length = after.bytes().take_while(u8::is_ascii_alphabetic).count();
        out.push_str(&rest[..at]);
        if length == 0 {
            // Un « : » qui n'ouvre pas un paramètre reste tel quel.
            out.push(':');
        } else {
            let key = &after[..length];
            let value = params.iter().find(|(name, _)| *name == key).map(|(_, value)| *value)?;
            if value.is_empty() {
                return None;
            }
            out.push_str(&encode_uri_component(value));
        }
        rest = &after[length..];
    }
    out.push_str(rest);
    Some(out)
}

/// Le préfixe sous lequel le serveur range ces routes, et le reste du chemin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyPathSplit {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub prefix: crate::wire::FixedStr,
    pub rest: String,
}

pub fn split_family_path(path: &str) -> FamilyPathSplit {
    let prefix = if path.starts_with("/api/family") {
        "/api/family"
    } else {
        "/api/admin"
    };
    // `slice` de JavaScript compte des unités UTF-16 ; le préfixe est ASCII.
    let rest: String = String::from_utf16_lossy(&path.encode_utf16().skip(prefix.len()).collect::<Vec<u16>>());
    FamilyPathSplit {
        prefix,
        rest: if rest.is_empty() { "/".to_owned() } else { rest },
    }
}

#[cfg(test)]
mod tests;
