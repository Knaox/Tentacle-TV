//! Les tests de `familyAccessModel.test.ts` et de `launchSettingsModel.test.ts`
//! (`apps/web`, gelé), TRANSCRITS — plus la lecture et l'écriture par la porte.

use serde_json::{Value, json};

use super::family_settings::{
    FamilyFeature as F, FamilyLevel as L, ProfilesLimit, access_changes_for, access_level_of, asks_nowhere,
    family_settings, profiles_limit_of,
};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn state(families: bool, guests: bool, create_family: bool, create_guests: bool) -> (Value, Value) {
    (
        json!({ "families": families, "guests": guests }),
        json!({ "createFamily": create_family, "createGuests": create_guests }),
    )
}

fn level(feature: F, (switches, defaults): (Value, Value)) -> L {
    access_level_of(feature, &switches, &defaults)
}

fn changes(feature: F, (switches, defaults): (Value, Value), wanted: L) -> (Option<Value>, Option<Value>) {
    access_changes_for(feature, &switches, &defaults, wanted)
}

#[test]
fn a_switch_turned_off_reads_off_whatever_the_default() {
    assert_eq!(level(F::Families, state(false, true, true, true)), L::Off);
    assert_eq!(level(F::Guests, state(true, false, true, true)), L::Off);
}

#[test]
fn turned_on_the_default_chooses_between_allowed_and_everyone() {
    assert_eq!(level(F::Families, state(true, true, false, true)), L::Allowed);
    assert_eq!(level(F::Families, state(true, true, true, false)), L::Everyone);
    assert_eq!(level(F::Guests, state(true, true, true, false)), L::Allowed);
    assert_eq!(level(F::Guests, state(true, true, false, true)), L::Everyone);
    // Chaque fonction lit SON interrupteur et SON défaut.
    assert_eq!(level(F::Guests, state(false, true, false, true)), L::Everyone);
}

#[test]
fn the_changes_write_the_default_first_and_only_what_moves() {
    // Couper ne touche que l'interrupteur.
    assert_eq!(
        changes(F::Families, state(true, true, true, true), L::Off),
        (None, Some(json!({ "families": false })))
    );
    // Rallumer pose le défaut ET l'interrupteur.
    assert_eq!(
        changes(F::Families, state(false, true, false, false), L::Everyone),
        (Some(json!({ "createFamily": true })), Some(json!({ "families": true })))
    );
    assert_eq!(
        changes(F::Guests, state(true, false, true, true), L::Allowed),
        (Some(json!({ "createGuests": false })), Some(json!({ "guests": true })))
    );
    // Entre deux positions allumées : le défaut seul.
    assert_eq!(
        changes(F::Guests, state(true, true, false, false), L::Everyone),
        (Some(json!({ "createGuests": true })), None)
    );
    // La position en place : rien à écrire.
    assert_eq!(
        changes(F::Families, state(true, true, false, false), L::Allowed),
        (None, None)
    );
    assert_eq!(
        changes(F::Guests, state(true, false, false, true), L::Off),
        (None, None)
    );
}

#[test]
fn guest_requests_are_off_by_default() {
    let requests = |switch: Option<bool>, default: Option<bool>| {
        (
            json!({ "families": true, "guests": true, "guestRequests": switch }),
            json!({ "createFamily": false, "createGuests": false, "grantGuestRequests": default }),
        )
    };
    assert_eq!(level(F::GuestRequests, requests(None, None)), L::Off);
    assert_eq!(level(F::GuestRequests, requests(Some(false), Some(true))), L::Off);
    assert_eq!(level(F::GuestRequests, requests(Some(true), Some(false))), L::Allowed);
    assert_eq!(level(F::GuestRequests, requests(Some(true), Some(true))), L::Everyone);
    assert_eq!(
        changes(F::GuestRequests, requests(Some(false), None), L::Allowed),
        (None, Some(json!({ "guestRequests": true })))
    );
    assert_eq!(
        changes(F::GuestRequests, requests(Some(true), Some(false)), L::Everyone),
        (Some(json!({ "grantGuestRequests": true })), None)
    );
    assert_eq!(
        changes(F::GuestRequests, requests(Some(true), Some(true)), L::Off),
        (None, Some(json!({ "guestRequests": false })))
    );
}

#[test]
fn the_launch_settings_start_from_the_server_answer() {
    // Ses défauts là où elle ne dit rien : allumé, partout.
    let old = json!({ "desktop": { "mode": "choice", "defaultOn": true }, "tv": { "mode": "off" } });
    let read = family_settings(&json!({ "families": true }), None, Some(&old), false);
    let launch = read.launch.expect("le réglage de lancement");
    assert!(launch.enabled && launch.platforms.iter().all(|(_, on)| *on));
    let chosen =
        json!({ "enabled": false, "platforms": { "desktop": true, "web": false, "mobile": true, "tv": true } });
    let launch = family_settings(&json!({}), None, Some(&chosen), false).launch.unwrap();
    assert!(!launch.enabled);
    assert_eq!(launch.platforms[1], ("web".to_owned(), false));
}

#[test]
fn turned_on_without_any_platform_is_said() {
    let none: Vec<(String, bool)> = ["desktop", "web", "mobile", "tv"]
        .iter()
        .map(|platform| ((*platform).to_owned(), false))
        .collect();
    assert!(asks_nowhere(true, &none));
    assert!(!asks_nowhere(false, &none));
    let mut some = none;
    some[2].1 = true;
    assert!(!asks_nowhere(true, &some));
}

#[test]
fn the_guest_requests_row_needs_an_extension_and_the_capability() {
    let switches = json!({ "families": false, "guests": true, "guestRequests": true, "requestExtension": true });
    let defaults = json!({ "createFamily": false, "createGuests": true, "grantGuestRequests": false });
    let with = family_settings(&switches, Some(&defaults), None, true);
    assert_eq!(with.rows.len(), 3);
    assert_eq!(with.rows[1].level, Some(L::Everyone));
    assert!(with.guests_need_families);
    // Sans la capacité, ou sans extension qui sait demander : deux rangées.
    assert_eq!(family_settings(&switches, Some(&defaults), None, false).rows.len(), 2);
    // Serveur d'avant les droits de création : l'interrupteur seul, pas de position.
    assert_eq!(family_settings(&switches, None, None, true).rows[0].level, None);
}

#[test]
fn through_the_door_the_default_is_written_before_the_switch() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/admin/family",
        200,
        r#"{"families":false,"guests":true}"#,
    );
    host.http.json(
        HttpMethod::Put,
        "/api/admin/family",
        200,
        r#"{"families":true,"guests":true}"#,
    );
    // Un serveur de test ne déclare rien : l'interrupteur seul part.
    let reply =
        host.ask(json!({ "domain": "admin", "type": "familyAccessSet", "feature": "families", "level": "everyone" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let sent: Vec<String> = host
        .http
        .requests()
        .iter()
        .filter(|request| request.method == HttpMethod::Put)
        .map(|request| String::from_utf8_lossy(request.body.as_deref().unwrap_or_default()).into_owned())
        .collect();
    assert_eq!(sent, vec![r#"{"families":true}"#.to_owned()]);
}

#[test]
fn the_profiles_limit_is_read_within_its_bounds() {
    let limit = |value: i64| ProfilesLimit { value, min: 2, max: 6 };
    assert_eq!(profiles_limit_of(&json!({ "families": true })), None);
    assert_eq!(profiles_limit_of(&json!({ "maxProfiles": 4 })), Some(limit(4)));
    assert_eq!(profiles_limit_of(&json!({ "maxProfiles": 1 })), Some(limit(2)));
    assert_eq!(profiles_limit_of(&json!({ "maxProfiles": 12 })), Some(limit(6)));
}

/// Un serveur 1.51.0 qui déclare `family.profilesLimit`.
fn limit_server() -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/config",
        200,
        r#"{"version":"1.51.0","capabilities":["family.profilesLimit"]}"#,
    );
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

#[test]
fn through_the_door_the_profiles_limit_is_read_and_written() {
    let host = limit_server();
    host.http.json(
        HttpMethod::Get,
        "/api/admin/family",
        200,
        r#"{"families":true,"guests":true,"maxProfiles":4}"#,
    );
    host.http
        .json(HttpMethod::Put, "/api/admin/family", 200, r#"{"maxProfiles":3}"#);
    let read = host.ask(json!({ "domain": "admin", "type": "familySettings" }));
    assert_eq!(
        read["data"]["maxProfiles"],
        json!({ "value": 4, "min": 2, "max": 6 }),
        "{read}"
    );
    let reply = host.ask(json!({ "domain": "admin", "type": "familyMaxProfilesSet", "value": 9 }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let sent: Vec<String> = host
        .http
        .requests()
        .iter()
        .filter(|request| request.method == HttpMethod::Put)
        .map(|request| String::from_utf8_lossy(request.body.as_deref().unwrap_or_default()).into_owned())
        .collect();
    // Bornée avant de partir : le serveur refuserait 9.
    assert_eq!(sent, vec![r#"{"maxProfiles":6}"#.to_owned()]);
}

#[test]
fn a_server_without_the_capability_shows_no_limit_and_refuses_to_set_it() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/admin/family",
        200,
        r#"{"families":true,"guests":true,"maxProfiles":4}"#,
    );
    let read = host.ask(json!({ "domain": "admin", "type": "familySettings" }));
    assert_eq!(read["data"]["maxProfiles"], Value::Null, "{read}");
    let reply = host.ask(json!({ "domain": "admin", "type": "familyMaxProfilesSet", "value": 3 }));
    assert_eq!(reply["status"], "refused", "{reply}");
}
