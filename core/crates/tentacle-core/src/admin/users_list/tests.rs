//! La liste des comptes : les règles de `userListModel.test.ts` (filtre,
//! recherche, tri, compteurs) et les tuiles du haut.

use serde_json::json;

use super::view::summary_of;
use super::{AdminUserEntry, AdminUsersRoster, UserFilter, UserSort, UsersQuery, users_view};
use crate::host::testing::TestHost;

const NOW: i64 = 1_800_000_000_000; // 2027-01-15T08:00:00Z
const DAY: i64 = 86_400_000;

fn iso(ms: i64) -> String {
    crate::offline::rules::js_date::js_date_to_iso_string(ms as f64).unwrap_or_default()
}

fn user(id: &str, name: &str, admin: bool, disabled: bool, active: Option<i64>) -> AdminUserEntry {
    AdminUserEntry {
        id: id.to_owned(),
        name: name.to_owned(),
        has_avatar: false,
        image_tag: None,
        last_activity_date: active.map(iso),
        last_login_date: None,
        is_administrator: admin,
        is_disabled: disabled,
        source: json!({ "id": id }),
    }
}

fn roster() -> AdminUsersRoster {
    AdminUsersRoster {
        users: Some(vec![
            user("c", "Zoé", false, false, Some(NOW - 3 * DAY)),
            user("a", "Émile", true, false, Some(NOW - 3_600_000)),
            user("b", "jean-luc", false, true, None),
        ]),
        error_status: None,
        devices: Some(["A", "a", "c"].map(|id| json!({ "jellyfinUserId": id })).to_vec()),
        read_at: NOW,
    }
}

fn names(host: &TestHost, query: UsersQuery) -> Vec<String> {
    let view = host.block_on(users_view(&host.context(), &roster(), &query));
    view.rows.into_iter().map(|r| r.user.name).collect()
}

#[test]
fn filters_searches_and_sorts_like_the_web_list() {
    let host = TestHost::new();
    let base = UsersQuery {
        locale: "fr".to_owned(),
        ..UsersQuery::default()
    };
    assert_eq!(names(&host, base.clone()), ["Émile", "jean-luc", "Zoé"]);
    let activity = UsersQuery {
        sort: UserSort::Activity,
        ..base.clone()
    };
    assert_eq!(names(&host, activity), ["Émile", "Zoé", "jean-luc"]);
    let role = UsersQuery {
        sort: UserSort::Role,
        ..base.clone()
    };
    assert_eq!(names(&host, role), ["Émile", "Zoé", "jean-luc"]);
    let admins = UsersQuery {
        filter: UserFilter::Admins,
        ..base.clone()
    };
    assert_eq!(names(&host, admins), ["Émile"]);
    // Accents, casse et ponctuation ignorés : « jean luc » retrouve « jean-luc ».
    let search = UsersQuery {
        query: " Jean Luc ".to_owned(),
        ..base
    };
    assert_eq!(names(&host, search), ["jean-luc"]);
}

#[test]
fn each_card_says_when_and_how_many_devices() {
    let host = TestHost::new();
    let query = UsersQuery {
        locale: "fr".to_owned(),
        ..UsersQuery::default()
    };
    let view = host.block_on(users_view(&host.context(), &roster(), &query));
    let emile = &view.rows[0];
    assert_eq!(emile.activity.as_deref(), Some("il y a 1 heure"));
    assert_eq!(emile.device_count, Some(2));
    assert_eq!(view.rows[1].activity, None);
    let counts = view.counts.unwrap();
    assert_eq!((counts.all, counts.admins, counts.disabled), (3, 1, 1));
}

#[test]
fn the_tiles_count_the_week_today_and_the_devices() {
    let r = roster();
    let users = r.users.unwrap();
    // Minuit à Paris (UTC+1) : l'activité d'il y a une heure est d'aujourd'hui, celle d'il y a trois jours non.
    let summary = summary_of(&users, r.devices.as_deref(), NOW, 60);
    assert_eq!((summary.accounts, summary.admins), (3, 1));
    assert_eq!((summary.active_week, summary.active_today), (2, 1));
    assert_eq!((summary.devices, summary.accounts_with_devices), (Some(3), 2));
    assert_eq!(summary_of(&users, None, NOW, 0).devices, None);
}

#[test]
fn an_unread_list_shows_nothing_to_count() {
    let host = TestHost::new();
    let failed = AdminUsersRoster {
        users: None,
        error_status: Some(503),
        devices: None,
        read_at: NOW,
    };
    let view = host.block_on(users_view(&host.context(), &failed, &UsersQuery::default()));
    assert!(view.counts.is_none() && view.rows.is_empty());
}

#[test]
fn la_fiche_recoit_la_photo_et_les_appareils_habilles() {
    let host = TestHost::with_server_session();
    let mut roster = roster();
    if let Some(users) = roster.users.as_mut() {
        users[1].has_avatar = true;
        users[1].image_tag = Some("etiq".to_owned());
    }
    roster.devices = Some(vec![json!({
        "id": "d1", "name": "Salon", "jellyfinUserId": "A",
        "lastSeen": iso(NOW - 3 * DAY), "createdAt": iso(NOW - 40 * DAY)
    })]);
    let query = UsersQuery {
        locale: "fr".to_owned(),
        ..UsersQuery::default()
    };
    let view = host.block_on(users_view(&host.context(), &roster, &query));
    let emile = view.rows.iter().find(|row| row.user.id == "a").expect("Émile");
    let photo = emile.photo.as_deref().expect("une photo");
    assert!(photo.contains("/Users/a/Images/Primary"), "{photo}");
    assert!(photo.contains("tag=etiq") && photo.contains("maxWidth=128"), "{photo}");
    let lines = emile.device_lines.as_ref().expect("ses appareils");
    assert_eq!(lines.len(), 1);
    assert_eq!((lines[0].id.as_str(), lines[0].name.as_str()), ("d1", "Salon"));
    assert_eq!(lines[0].seen.as_deref(), Some("il y a 3 jours"));
    assert_eq!(lines[0].paired_on.as_deref(), Some("6 déc. 2026"));
    // Sans photo : l'initiale ; sans appareil : une liste vide (jamais « illisible »).
    let zoe = view.rows.iter().find(|row| row.user.id == "c").expect("Zoé");
    assert_eq!(zoe.photo, None);
    assert_eq!(zoe.device_lines.as_ref().map(Vec::len), Some(0));
}
