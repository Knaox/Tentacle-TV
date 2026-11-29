//! Les SECTIONS de l'administration — portage de
//! `apps/web/src/components/admin/adminSections.tsx` (la liste, l'ordre, les
//! groupes, ce qui les fait paraître). Une seule liste pour le rail et pour
//! « Toutes les sections » de la vue d'ensemble sur un téléphone.
//!
//! Une section qui exige une capacité du serveur n'existe que s'il la
//! déclare ; « Famille » n'existe que si le serveur a la Famille
//! (`features.family`, `isFamilyAvailable`). Les libellés sont des clés i18n
//! de l'espace `admin` (`nav<Section>`, `hint<Section>`, `group<Groupe>`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::mobile::is_family_available;

pub const OVERVIEW_ID: &str = "overview";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminSection {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    /// Clé i18n du libellé (`admin:navUsers`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label: crate::wire::FixedStr,
    /// Clé i18n de la phrase qui dit ce qu'elle contient ; `null` : la vue d'ensemble.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub hint: Option<crate::wire::FixedStr>,
    /// Clé i18n du groupe ; `null` : hors groupe (la vue d'ensemble).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub group: Option<crate::wire::FixedStr>,
    /// Le nom de l'icône (Phosphor), pour le système de design.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub icon: crate::wire::FixedStr,
}

struct Entry {
    id: &'static str,
    nav: &'static str,
    hint: Option<&'static str>,
    group: Option<&'static str>,
    icon: &'static str,
    capability: Option<&'static str>,
    family: bool,
}

const ACTIVITY: Option<&str> = Some("groupActivity");
const ACCESS: Option<&str> = Some("groupUsersAccess");
const MEDIA: Option<&str> = Some("groupMedia");
const SERVER: Option<&str> = Some("groupServer");

const fn entry(
    id: &'static str,
    nav: &'static str,
    hint: &'static str,
    group: Option<&'static str>,
    icon: &'static str,
) -> Entry {
    Entry {
        id,
        nav,
        hint: Some(hint),
        group,
        icon,
        capability: None,
        family: false,
    }
}

const ENTRIES: [Entry; 11] = [
    Entry {
        id: OVERVIEW_ID,
        nav: "navOverview",
        hint: None,
        group: None,
        icon: "squares-four",
        capability: None,
        family: false,
    },
    entry("sessions", "navSessions", "hintSessions", ACTIVITY, "monitor-play"),
    entry("tickets", "navTickets", "hintTickets", ACTIVITY, "lifebuoy"),
    entry("users", "navUsers", "hintUsers", ACCESS, "users"),
    Entry {
        family: true,
        ..entry("family", "navFamily", "hintFamily", ACCESS, "hand-heart")
    },
    entry("downloads", "navDownloads", "hintDownloads", ACCESS, "download-simple"),
    entry("services", "navServices", "hintServices", MEDIA, "hard-drives"),
    entry("metadata", "navMetadata", "hintMetadata", MEDIA, "database"),
    Entry {
        capability: Some("admin.remoteAccess"),
        ..entry("remote-access", "navRemoteAccess", "hintRemoteAccess", SERVER, "globe")
    },
    entry("plugins", "navPlugins", "hintPlugins", SERVER, "puzzle-piece"),
    entry("system", "navSystem", "hintSystem", SERVER, "sliders-horizontal"),
];

/// Les sections visibles, d'après ce que le serveur déclare et sa Famille.
pub fn admin_sections(has: impl Fn(&str) -> bool, family: bool) -> Vec<AdminSection> {
    ENTRIES
        .iter()
        .filter(|e| (!e.family || family) && e.capability.is_none_or(&has))
        .map(|e| AdminSection {
            id: e.id,
            label: e.nav,
            hint: e.hint,
            group: e.group,
            icon: e.icon,
        })
        .collect()
}

/// Les adresses servies SOUS une autre section : « Invitations » allume « Utilisateurs ».
pub fn active_admin_section(path: &str) -> String {
    let rest = path.strip_prefix("/admin").unwrap_or(path).trim_start_matches('/');
    match rest.split('/').next().unwrap_or("") {
        "" => OVERVIEW_ID.to_owned(),
        "invites" => "users".to_owned(),
        first => first.to_owned(),
    }
}

/// Les sections, lues pour la session (la Famille d'après `GET /api/config`).
pub async fn read_admin_sections(context: &CoreContext) -> Result<Vec<AdminSection>, Refusal> {
    let server = context.tentacle()?;
    let config = server.get::<Value>("/api/config").await.ok();
    let version = config
        .as_ref()
        .and_then(|c| c.pointer("/features/family/v"))
        .and_then(Value::as_f64);
    // L'administration est en ligne, en session personnelle : `features.family` suffit.
    let family = is_family_available(version, false);
    Ok(admin_sections(|key| context.capabilities.server_has(key), family))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_follow_the_server() {
        let ids = |sections: Vec<AdminSection>| sections.iter().map(|s| s.id).collect::<Vec<_>>();
        let all = admin_sections(|_| true, true);
        assert_eq!(ids(all).len(), 11);
        let old = admin_sections(|_| false, false);
        assert!(!ids(old.clone()).contains(&"remote-access") && !ids(old).contains(&"family"));
        assert_eq!(active_admin_section("/admin"), "overview");
        assert_eq!(active_admin_section("/admin/invites"), "users");
        assert_eq!(active_admin_section("/admin/plugins/vigie"), "plugins");
    }
}
