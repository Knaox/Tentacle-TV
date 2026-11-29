//! La VUE de la liste des comptes : filtre, recherche (le comparateur partagé :
//! accents, casse et ponctuation ignorés), tri (le nom départage toujours, par
//! la collation de la langue — l'hôte compare), compteurs et « il y a… ».

use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::Value;

use super::{AdminUserEntry, AdminUsersRoster, FilterCounts, UserFilter, UserRow, UserSort, UsersQuery};
use super::{DateWords, DeviceLine, UsersSummary, UsersView, absolute_time, medium_date, relative_time};
use crate::accounts::user_rights::normalize_jellyfin_id;
use crate::context::CoreContext;
use crate::host::TextCollation;
use crate::library::search::text::matches_search;
use crate::offline::rules::js_date::js_date_parse;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// Horodatage d'une date Jellyfin ; 0 pour « jamais », qui se range après tout.
fn time_of(iso: Option<&str>) -> i64 {
    iso.and_then(js_date_parse).map(|d| d.ms as i64).unwrap_or(0)
}

fn matches_filter(user: &AdminUserEntry, filter: UserFilter) -> bool {
    match filter {
        UserFilter::All => true,
        UserFilter::Admins => user.is_administrator,
        UserFilter::Disabled => user.is_disabled,
    }
}

fn count(users: &[AdminUserEntry], keep: impl Fn(&AdminUserEntry) -> bool) -> u32 {
    users.iter().filter(|u| keep(u)).count() as u32
}

/// Les comptes actifs depuis `since` — « jamais » n'en est pas.
fn active_since(users: &[AdminUserEntry], since: i64) -> u32 {
    count(users, |u| {
        let time = time_of(u.last_activity_date.as_deref());
        time > 0 && time >= since
    })
}

/// Minuit local du jour de `now`, en ms UTC.
fn local_midnight(now: i64, tz_offset_minutes: i32) -> i64 {
    let offset = i64::from(tz_offset_minutes) * 60_000;
    (now + offset).div_euclid(DAY_MS) * DAY_MS - offset
}

/// Le compte d'un appareil jumelé (identifiant normalisé).
pub fn device_owner(device: &Value) -> String {
    normalize_jellyfin_id(device.get("jellyfinUserId").and_then(Value::as_str).unwrap_or(""))
}

pub(super) fn summary_of(users: &[AdminUserEntry], devices: Option<&[Value]>, now: i64, tz: i32) -> UsersSummary {
    let owners: HashSet<String> = devices.unwrap_or_default().iter().map(device_owner).collect();
    UsersSummary {
        accounts: users.len() as u32,
        admins: count(users, |u| u.is_administrator),
        active_week: active_since(users, now - 7 * DAY_MS),
        active_today: active_since(users, local_midnight(now, tz)),
        devices: devices.map(|d| d.len() as u32),
        accounts_with_devices: owners.len() as u32,
    }
}

/// L'adresse de la photo d'un compte (`UserAvatar.tsx` : 128 de large pour la carte comme pour la
/// fiche — une seule adresse, donc une seule image en cache ; l'étiquette la renouvelle).
fn photo_of(context: &CoreContext, user: &AdminUserEntry) -> Option<String> {
    let jellyfin = context.jellyfin().ok().filter(|_| user.has_avatar)?;
    let mut query = vec![("maxWidth", "128"), ("quality", "85")];
    if let Some(tag) = user.image_tag.as_deref() {
        query.push(("tag", tag));
    }
    Some(jellyfin.url(
        &format!("/Users/{}/Images/Primary", crate::text::encode_uri_component(&user.id)),
        &query,
    ))
}

fn device_line(device: &Value, now: i64, query: &UsersQuery) -> DeviceLine {
    let text = |key: &str| device.get(key).and_then(Value::as_str);
    let at = |key: &str| text(key).and_then(js_date_parse).map(|date| date.ms as i64);
    DeviceLine {
        id: text("id").unwrap_or_default().to_owned(),
        name: text("name").unwrap_or_default().to_owned(),
        seen: at("lastSeen").map(|ms| relative_time(ms, now, &query.locale)),
        paired_on: at("createdAt").map(|ms| medium_date(ms, &query.locale, query.tz_offset_minutes)),
    }
}

/// `admin.usersView` — la page, d'après la relève et ce que l'écran demande.
pub async fn users_view(context: &CoreContext, roster: &AdminUsersRoster, query: &UsersQuery) -> UsersView {
    let Some(users) = roster.users.as_deref() else {
        return UsersView {
            counts: None,
            summary: None,
            rows: Vec::new(),
        };
    };
    let me = context.session.user_id().map(|id| normalize_jellyfin_id(&id));
    let needle = query.query.trim();
    let mut list: Vec<&AdminUserEntry> = users
        .iter()
        .filter(|u| matches_filter(u, query.filter) && (needle.is_empty() || matches_search(&u.name, needle)))
        .collect();
    let collation = TextCollation::default().locale(query.locale.clone()).base().numeric();
    let names: Vec<String> = list.iter().map(|u| u.name.clone()).collect();
    let order = context.services.collate(names, &collation).await.ok();
    let by_name = |a: usize, b: usize| order.as_ref().map_or(Ordering::Equal, |o| o.compare(a, b));
    let mut indices: Vec<usize> = (0..list.len()).collect();
    indices.sort_by(|&a, &b| {
        let (x, y) = (list[a], list[b]);
        let primary = match query.sort {
            UserSort::Name => Ordering::Equal,
            UserSort::Activity => {
                time_of(y.last_activity_date.as_deref()).cmp(&time_of(x.last_activity_date.as_deref()))
            }
            UserSort::Role => y
                .is_administrator
                .cmp(&x.is_administrator)
                .then(x.is_disabled.cmp(&y.is_disabled)),
        };
        primary.then_with(|| by_name(a, b))
    });
    list = indices.into_iter().map(|i| list[i]).collect();
    let devices = roster.devices.as_deref();
    let rows = list
        .into_iter()
        .map(|user| {
            let id = normalize_jellyfin_id(&user.id);
            let at = user.last_activity_date.as_deref().and_then(js_date_parse);
            let words = |iso: Option<&str>| {
                iso.and_then(js_date_parse).map(|d| DateWords {
                    relative: relative_time(d.ms as i64, roster.read_at, &query.locale),
                    absolute: absolute_time(d.ms as i64, &query.locale, query.tz_offset_minutes),
                    at: d.ms as i64,
                })
            };
            let own: Option<Vec<Value>> =
                devices.map(|d| d.iter().filter(|o| device_owner(o) == id).cloned().collect());
            UserRow {
                is_self: me.as_deref() == Some(id.as_str()),
                device_count: own.as_ref().map(|d| d.len() as u32),
                device_lines: own
                    .as_ref()
                    .map(|list| list.iter().map(|d| device_line(d, roster.read_at, query)).collect()),
                photo: photo_of(context, user),
                devices: own,
                activity: at.map(|d| relative_time(d.ms as i64, roster.read_at, &query.locale)),
                last_activity: words(user.last_activity_date.as_deref()),
                login_known: user.source.get("lastLoginDate").is_some(),
                last_login: words(user.last_login_date.as_deref()),
                user: user.clone(),
            }
        })
        .collect();
    UsersView {
        counts: Some(FilterCounts {
            all: users.len() as u32,
            admins: count(users, |u| u.is_administrator),
            disabled: count(users, |u| u.is_disabled),
        }),
        summary: Some(summary_of(users, devices, roster.read_at, query.tz_offset_minutes)),
        rows,
    }
}
