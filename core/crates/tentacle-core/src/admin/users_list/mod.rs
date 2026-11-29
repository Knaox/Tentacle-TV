//! Admin › Utilisateurs : la liste des comptes (`userListModel.ts`,
//! `UsersSummary.tsx`, `UserCard.tsx`). Deux temps : la RELÈVE (les comptes
//! et les appareils jumelés, lus une fois) puis la VUE — recherche, filtre,
//! tri, compteurs, « Actif il y a… » — rejouée à chaque frappe sans relire
//! le serveur.

mod absolute_time;
mod relative_time;
#[cfg(test)]
mod tests;
mod view;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;

pub use absolute_time::{absolute_time, full_date_time, medium_date, medium_date_time};
pub use relative_time::relative_time;
pub use view::{device_owner, users_view};

/// Un compte tel que `GET /api/admin/users` le rend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserEntry")]
pub struct AdminUserEntry {
    pub id: String,
    pub name: String,
    pub has_avatar: bool,
    pub image_tag: Option<String>,
    pub last_activity_date: Option<String>,
    pub last_login_date: Option<String>,
    pub is_administrator: bool,
    pub is_disabled: bool,
    /// Le compte tel que reçu (la fiche le relit).
    #[ts(type = "unknown")]
    pub source: Value,
}

/// La relève : les comptes (ou le statut HTTP de l'échec) et les appareils jumelés.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUsersRoster")]
pub struct AdminUsersRoster {
    pub users: Option<Vec<AdminUserEntry>>,
    /// Statut HTTP de l'échec (0 : le réseau) ; `null` sans échec.
    pub error_status: Option<u16>,
    /// Les appareils jumelés (`GET /api/pair/devices`) ; `null` : la liste n'a pas pu être lue.
    #[ts(type = "Array<unknown> | null")]
    pub devices: Option<Vec<Value>>,
    /// L'heure de la relève : les « il y a… » se comptent depuis elle.
    pub read_at: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserFilter")]
pub enum UserFilter {
    #[default]
    All,
    Admins,
    Disabled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserSort")]
pub enum UserSort {
    #[default]
    Name,
    Activity,
    Role,
}

/// Ce que l'écran demande à la liste.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUsersQuery")]
pub struct UsersQuery {
    pub query: String,
    pub filter: UserFilter,
    pub sort: UserSort,
    /// La langue de l'interface (tri et « il y a… »).
    pub locale: String,
    /// Le décalage de l'heure locale (minuit, pour « dont N aujourd'hui »).
    pub tz_offset_minutes: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserFilterCounts")]
pub struct FilterCounts {
    pub all: u32,
    pub admins: u32,
    pub disabled: u32,
}

/// Les trois tuiles du haut de la page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUsersSummary")]
pub struct UsersSummary {
    pub accounts: u32,
    pub admins: u32,
    pub active_week: u32,
    pub active_today: u32,
    /// `null` : les appareils n'ont pas pu être lus.
    pub devices: Option<u32>,
    pub accounts_with_devices: u32,
}

/// Un compte dans la grille.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserRow")]
pub struct UserRow {
    pub user: AdminUserEntry,
    pub is_self: bool,
    /// `null` : les appareils n'ont pas pu être lus.
    pub device_count: Option<u32>,
    /// Ses appareils jumelés (la fiche les montre) ; `null` : illisibles.
    #[ts(type = "Array<unknown> | null")]
    pub devices: Option<Vec<Value>>,
    /// « le mois dernier » — `null` : jamais (ou date illisible).
    pub activity: Option<String>,
    /// La dernière activité, dite deux fois (la fiche) ; `null` : jamais.
    pub last_activity: Option<DateWords>,
    /// Le serveur dit la dernière connexion (1.19.3 ou plus) ; sinon la fiche tait la ligne.
    pub login_known: bool,
    pub last_login: Option<DateWords>,
    /// L'adresse de sa photo (`UserAvatar.tsx`, étiquette comprise) ; `null` : l'initiale.
    #[serde(default)]
    pub photo: Option<String>,
    /// Ses appareils jumelés, habillés pour la fiche ; `null` : illisibles.
    #[serde(default)]
    pub device_lines: Option<Vec<DeviceLine>>,
}

/// Un appareil jumelé dans la fiche (`UserDevicesSection.tsx`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUserDeviceLine")]
pub struct DeviceLine {
    pub id: String,
    pub name: String,
    /// « il y a 3 jours » — `null` : jamais vu (ou date illisible).
    pub seen: Option<String>,
    /// « 16 nov. 2026 » — `null` : date illisible.
    pub paired_on: Option<String>,
}

/// Une date dite « le mois dernier » et « 15 octobre 2026 à 20:05 ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminDateWords")]
pub struct DateWords {
    pub relative: String,
    /// Écrite ici avec le décalage d'AUJOURD'HUI : l'hôte qui sait les fuseaux (`format_date`) la récrit.
    pub absolute: String,
    /// L'instant (ms UTC), pour que l'hôte l'écrive lui-même.
    pub at: i64,
}

/// Ce que montre la page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminUsersView")]
pub struct UsersView {
    /// `null` tant que la liste n'est pas arrivée.
    pub counts: Option<FilterCounts>,
    pub summary: Option<UsersSummary>,
    /// Ceux qui passent la recherche et le filtre, dans l'ordre demandé.
    pub rows: Vec<UserRow>,
}

fn entry_of(value: &Value) -> Option<AdminUserEntry> {
    let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    let flag = |key: &str| value.get(key).and_then(Value::as_bool).unwrap_or(false);
    Some(AdminUserEntry {
        id: text("id")?,
        name: text("name").unwrap_or_default(),
        has_avatar: flag("hasAvatar"),
        image_tag: text("imageTag"),
        last_activity_date: text("lastActivityDate"),
        last_login_date: text("lastLoginDate"),
        is_administrator: flag("isAdministrator"),
        is_disabled: flag("isDisabled"),
        source: value.clone(),
    })
}

/// `admin.usersRoster` — les comptes et les appareils jumelés, relus.
pub async fn read_users_roster(context: &CoreContext) -> Result<AdminUsersRoster, Refusal> {
    use super::user_sheet::exchange;
    let read_at = context.now_ms();
    let (users, error_status) = match exchange(context, HttpMethod::Get, "/api/admin/users", None).await {
        Ok((status, Value::Array(list))) if (200..300).contains(&status) => {
            (Some(list.iter().filter_map(entry_of).collect()), None)
        }
        Ok((status, _)) => (None, Some(status)),
        Err(_) => (None, Some(0)),
    };
    let devices = match exchange(context, HttpMethod::Get, "/api/pair/devices", None).await {
        Ok((status, Value::Array(list))) if (200..300).contains(&status) => Some(list),
        _ => None,
    };
    Ok(AdminUsersRoster {
        users,
        error_status,
        devices,
        read_at,
    })
}
