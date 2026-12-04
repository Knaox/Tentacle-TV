//! Admin › Famille › « Familles du serveur » : la composition qui tient, la lecture des réponses,
//! et les gestes par leur route (dont le refus d'un serveur qui ne sait pas composer).

use serde_json::{Value, json};

use super::admin_families::{
    AdminMemberDraft, AdminMemberRole, ComposeProblem, candidates_of, compose_problem, families_view,
};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn member(id: &str) -> AdminMemberDraft {
    AdminMemberDraft {
        user_id: id.to_owned(),
        role: AdminMemberRole::Member,
        create_guests: false,
    }
}

#[test]
fn a_composition_needs_an_owner_and_fits_the_limit() {
    assert_eq!(compose_problem(None, &[], 6), Some(ComposeProblem::Empty));
    assert_eq!(
        compose_problem(None, &[member("b")], 6),
        Some(ComposeProblem::PickOwner)
    );
    assert_eq!(compose_problem(Some("a"), &[], 6), None);
    assert_eq!(compose_problem(Some("a"), &[member("b"), member("c")], 3), None);
    assert_eq!(
        compose_problem(Some("a"), &[member("b"), member("c")], 2),
        Some(ComposeProblem::TooMany)
    );
}

#[test]
fn a_composition_never_lists_an_account_twice() {
    // Les tirets et la casse d'un identifiant Jellyfin ne font pas deux comptes.
    assert_eq!(
        compose_problem(Some("AB-CD"), &[member("abcd")], 6),
        Some(ComposeProblem::Duplicate)
    );
    assert_eq!(
        compose_problem(Some("a"), &[member("b"), member("B")], 6),
        Some(ComposeProblem::Duplicate)
    );
}

fn listing() -> Value {
    json!({
        "v": 2,
        "switches": { "families": true, "guests": true },
        "limits": { "maxProfiles": 3, "maxGuests": 3 },
        "families": [{
            "id": "f1",
            "owner": { "userId": "u0", "name": "Léa" },
            "profiles": [
                { "userId": "u1", "kind": "member", "name": "Tom", "hasPin": false, "parent": true,
                  "rights": { "createGuests": true } },
                { "userId": "u0", "kind": "owner", "name": "Léa", "hasPin": true, "rights": null },
                { "userId": "g1", "kind": "guest", "name": "Mamie", "hasPin": false, "createdByName": "Léa" }
            ],
            "pendingInvitations": [],
            "createdAt": "2026-12-04T02:00:00.000Z"
        }]
    })
}

#[test]
fn the_list_puts_the_owner_first_and_counts_against_the_limit() {
    let view = families_view(&listing());
    assert!(view.enabled);
    assert_eq!(view.max_profiles, 3);
    let family = &view.families[0];
    assert_eq!(family.owner_name, "Léa");
    let names: Vec<&str> = family.members.iter().map(|profile| profile.name.as_str()).collect();
    assert_eq!(names, ["Léa", "Tom"]);
    assert_eq!(family.members[1].role, AdminMemberRole::Parent);
    assert!(family.members[1].create_guests && family.members[0].has_pin);
    assert_eq!(family.guests[0].created_by_name.as_deref(), Some("Léa"));
    // Trois profils sur trois : plus de place.
    assert_eq!(family.profiles, 3);
    assert!(!family.has_room);
}

#[test]
fn a_taken_account_says_where_it_is() {
    let raw = json!([
        { "userId": "u1", "name": "Tom", "imageTag": null, "isAdministrator": false,
          "family": { "id": "f1", "role": "member", "ownerName": "Léa" } },
        { "userId": "u2", "name": "Zoé", "imageTag": null, "isAdministrator": true, "family": null }
    ]);
    let candidates = candidates_of(&raw);
    assert!(!candidates[0].free());
    assert_eq!(candidates[0].family_owner_name.as_deref(), Some("Léa"));
    assert!(candidates[1].free() && candidates[1].is_administrator);
}

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    host.ask(intent)
}

fn host_declaring(capabilities: &[&str]) -> TestHost {
    let host = TestHost::with_server_session();
    let config = json!({ "version": "1.50.0", "capabilities": capabilities }).to_string();
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

fn admin_calls(host: &TestHost) -> usize {
    host.http
        .urls()
        .iter()
        .filter(|url| url.contains("/api/admin/family/families"))
        .count()
}

#[test]
fn a_server_that_cannot_compose_has_no_list_without_error() {
    let host = host_declaring(&[]);
    let reply = ask(&host, json!({ "type": "adminFamilies" }));
    assert_eq!(
        (&reply["status"], &reply["data"]),
        (&json!("ok"), &Value::Null),
        "{reply}"
    );
    let refused = ask(&host, json!({ "type": "adminDissolveFamily", "familyId": "f1" }));
    assert_eq!(refused["code"], "not_available");
    assert_eq!(admin_calls(&host), 0, "rien ne part");
}

#[test]
fn composing_sends_the_owner_and_the_roles_then_reads_the_list_again() {
    let host = host_declaring(&["family.adminFamilies"]);
    host.http
        .json(HttpMethod::Post, "/api/admin/family/families", 200, r#"{"id":"f1"}"#);
    host.http.json(
        HttpMethod::Get,
        "/api/admin/family/families",
        200,
        &listing().to_string(),
    );
    let reply = ask(
        &host,
        json!({ "type": "adminCreateFamily", "ownerUserId": "u0",
            "members": [{ "userId": "u1", "role": "parent", "createGuests": true }] }),
    );
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"]["families"][0]["ownerName"], "Léa");
    let sent = host
        .http
        .requests()
        .into_iter()
        .find(|request| request.method == HttpMethod::Post)
        .expect("la composition part au serveur");
    assert_eq!(
        serde_json::from_slice::<Value>(sent.body.as_deref().unwrap_or_default()).ok(),
        Some(json!({ "ownerUserId": "u0", "members": [{ "userId": "u1", "role": "parent", "createGuests": true }] }))
    );
}

#[test]
fn a_refusal_keeps_its_family_code() {
    let host = host_declaring(&["family.adminFamilies"]);
    host.http.json(
        HttpMethod::Post,
        "/api/admin/family/families",
        409,
        r#"{"code":"family.already_in_family","message":"…","userId":"u1"}"#,
    );
    let reply = ask(
        &host,
        json!({ "type": "adminCreateFamily", "ownerUserId": "u0", "members": [{ "userId": "u1" }] }),
    );
    assert_eq!(reply["code"], "family.already_in_family", "{reply}");
}
