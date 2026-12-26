//! La page « Famille » par la PORTE : ce qu'un propriétaire et un membre y trouvent, la fiche d'un
//! profil, un geste qui dit pourquoi il est refusé.

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost};

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("family");
    host.ask(intent)
}

fn overview(role: &str, guests: bool) -> Value {
    let owner = role == "owner";
    json!({
        "account": { "canOwn": owner, "canJoin": false, "reviewAccount": false, "hasPin": false, "personalSession": true },
        "switches": { "families": true, "guests": guests },
        "limits": { "maxProfiles": 6, "maxGuests": 3 }, "incoming": [],
        "family": {
            "id": "f1", "role": role, "owner": { "userId": if owner { TEST_USER_ID } else { "sam" }, "name": "Sam" },
            "rights": { "manageMembers": owner, "createGuests": owner, "manageGuests": if owner { "all" } else { "own" }, "manageMinors": owner },
            "profiles": [
                { "userId": if owner { TEST_USER_ID } else { "sam" }, "kind": "owner", "name": "Sam", "color": "violet", "hasPin": false },
                { "userId": "theo", "kind": "guest", "name": "Théo", "color": "teal", "hasPin": true, "createdBy": TEST_USER_ID, "createdByName": "Sam", "guestRights": { "requestTitles": false },
                  "parental": { "maxParentalRating": 12, "maxParentalSubRating": null, "blockUnratedItems": [], "blockedTags": [], "accessSchedules": [] } },
            ],
            "pendingInvitations": [{ "id": "i1", "inviteeUserId": "lou", "inviteeName": "Lou", "createdAt": "2026-12-01T00:00:00.000Z", "expiresAt": "2026-12-08T00:00:00.000Z" }],
        },
    })
}

fn with(view: &Value) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/family", 200, &view.to_string());
    host
}

#[test]
fn an_owner_sees_everyone_and_what_makes_the_family_grow() {
    let host = with(&overview("owner", true));
    let page = ask(&host, json!({ "type": "familyPage" }))["data"].clone();
    assert_eq!((&page["empty"], &page["direct"]), (&json!(false), &json!(false)));
    assert_eq!(
        page["places"],
        json!({ "profiles": 3, "guests": 1, "maxProfiles": 6, "maxGuests": 3 })
    );
    let theo = &page["people"][1];
    assert_eq!(
        theo["caption"],
        json!({ "key": "familyMobile:page.ageUpTo", "age": 12 })
    );
    assert_eq!((&theo["opens"], &theo["own"]), (&json!(true), &json!(false)));
    assert_eq!(
        (&page["invite"]["shown"], &page["addGuest"]["shown"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(page["sent"][0]["name"], "Lou");
    assert_eq!((&page["canDissolve"], &page["canLeave"]), (&json!(true), &json!(false)));
    assert_eq!(page["ownPin"], json!({ "hasPin": false, "advised": true }));
}

#[test]
fn a_member_leaves_and_learns_why_he_adds_no_one() {
    let host = with(&overview("member", true));
    let page = ask(&host, json!({ "type": "familyPage" }))["data"].clone();
    assert_eq!((&page["canLeave"], &page["ownerName"]), (&json!(true), &json!("Sam")));
    assert_eq!(page["invite"]["shown"], false);
    assert_eq!(
        page["sent"],
        json!([]),
        "les invitations en attente sont au propriétaire"
    );
    let notes = page["notes"].as_array().expect("des notes");
    assert!(notes.contains(&json!("familyWeb:shared.memberNotice")));
}

#[test]
fn the_sheet_of_a_guest_offers_what_the_server_lets_one_change() {
    let host = with(&overview("owner", true));
    let sheet = ask(&host, json!({ "type": "familyPerson", "userId": "theo" }))["data"].clone();
    assert_eq!((&sheet["pin"], &sheet["canRemove"]), (&json!(true), &json!(true)));
    assert_eq!(
        ask(&host, json!({ "type": "familyPerson", "userId": "partie" }))["data"],
        Value::Null
    );
}

#[test]
fn a_refused_code_says_how_many_tries_are_left() {
    let host = with(&overview("owner", true));
    let body = json!({ "code": "family.pin_invalid", "message": "", "attemptsLeft": 2 });
    host.http
        .json(HttpMethod::Put, "/api/family/pin", 403, &body.to_string());
    let refused = ask(
        &host,
        json!({ "type": "familySetOwnPin", "next": "1234", "current": "0000" }),
    );
    assert_eq!(
        (&refused["status"], &refused["code"]),
        (&json!("refused"), &json!("family.pin_invalid"))
    );
    let words = ask(&host, json!({ "type": "familyRefusal" }))["data"].clone();
    assert_eq!(
        words,
        json!({ "key": "family:errors.pin_invalid", "attemptsLeft": 2, "untilMs": null })
    );
}

#[test]
fn without_a_server_the_same_page_speaks_of_the_family_kept_by_jellyfin() {
    let host = TestHost::with_direct_session();
    let page = ask(&host, json!({ "type": "familyPage" }))["data"].clone();
    assert_eq!(
        (&page["direct"], &page["joined"], &page["canFound"]),
        (&json!(true), &json!(false), &json!(true))
    );
    assert_eq!(page["invite"]["shown"], false, "personne n'invite à distance");
    let refused = ask(&host, json!({ "type": "familyInvite", "userId": "x" }));
    assert_eq!(refused["code"], "family_not_here");
}
