//! La Famille par la PORTE : une intention JSON → la réponse JSON, telle
//! qu'un client la reçoit.

use serde_json::json;

use super::testing::host_at;

/// 2026-11-12T15:00:00.000Z.
const NOW: i64 = 1_794_495_600_000;

#[test]
fn rights_of_a_member_answer_through_the_door() {
    let host = host_at(NOW);
    let reply = host.ask(json!({
        "domain": "family", "type": "rightsOf",
        "role": "member", "memberRights": { "createGuests": true },
        "switches": { "families": true, "guests": true },
    }));
    assert_eq!(reply["status"], "ok");
    assert_eq!(
        (&reply["domain"], &reply["type"]),
        (&json!("family"), &json!("rightsOf"))
    );
    assert_eq!(
        reply["data"],
        json!({ "manageMembers": false, "createGuests": true, "manageGuests": "own", "manageRoles": false, "manageMinors": false })
    );
}

#[test]
fn the_pin_pad_reads_the_host_clock_never_the_client() {
    let host = host_at(NOW);
    let locked = json!({ "domain": "family", "type": "pinEntryFor", "lockedUntil": "2026-11-12T15:15:00.000Z" });
    let reply = host.ask(locked.clone());
    assert_eq!(reply["data"]["phase"], "locked");
    let entry = reply["data"].clone();
    let lock = host.ask(json!({ "domain": "family", "type": "pinLock", "entry": entry }));
    assert_eq!(lock["data"], json!({ "lapsed": null, "remainingMs": 15 * 60_000 }));
    // Le quart d'heure passé : le blocage a cessé, le pavé se rouvre.
    host.advance(15 * 60_000);
    assert_eq!(host.ask(locked)["data"]["phase"], "typing");
    let lock = host.ask(json!({ "domain": "family", "type": "pinLock", "entry": entry }));
    assert_eq!(lock["data"]["lapsed"]["phase"], "typing");
}

#[test]
fn a_server_refusal_becomes_a_screen() {
    let host = host_at(NOW);
    let body = json!({ "code": "family.pin_invalid", "message": "Code faux", "attemptsLeft": 2 });
    let reply = host.ask(json!({ "domain": "family", "type": "refusal", "status": 403, "body": body }));
    assert_eq!(reply["data"]["refusal"]["kind"], "pinInvalid");
    assert_eq!(reply["data"]["refusal"]["attemptsLeft"].as_f64(), Some(2.0));
    assert_eq!(reply["data"]["reloadsProfiles"], false);
    let error = host.ask(json!({ "domain": "family", "type": "errorOf", "source": body.to_string() }));
    assert_eq!(error["data"]["key"], "family:errors.pin_invalid");
    // Un échec qui n'est pas de la Famille : rien.
    let none = host.ask(json!({ "domain": "family", "type": "errorOf", "source": { "error": "x" } }));
    assert_eq!(none["data"], json!(null));
}

#[test]
fn routes_come_from_the_frozen_contract() {
    let host = host_at(NOW);
    let reply = host
        .ask(json!({ "domain": "family", "type": "route", "name": "setGuestPin", "params": { "userId": "abc def" } }));
    assert_eq!(
        reply["data"],
        json!({ "method": "PUT", "path": "/api/family/guests/abc%20def/pin", "callers": ["personal", "ownerProfile", "memberProfile"] })
    );
    for intent in [
        json!({ "domain": "family", "type": "route", "name": "setGuestPin" }),
        json!({ "domain": "family", "type": "route", "name": "nope" }),
    ] {
        assert_eq!(
            host.ask(intent),
            json!({ "status": "refused", "code": "family_route_invalid" })
        );
    }
}

#[test]
fn limits_and_server_side_rules_answer_too() {
    let host = host_at(NOW);
    let limits = host.ask(json!({ "domain": "family", "type": "limits" }));
    assert_eq!(limits["data"]["maxProfiles"], 6);
    assert_eq!(
        limits["data"]["pinLockStepsMs"],
        json!([900_000, 3_600_000, 14_400_000, 86_400_000])
    );
    let full = json!({ "members": 5, "guests": 0, "pendingInvitations": 0 });
    let capacity = host.ask(json!({ "domain": "family", "type": "capacity", "kind": "member", "counts": full }));
    assert_eq!(capacity["data"], "family.full");
    let state = json!({ "failures": 4, "lockCount": 0, "lockedUntil": null });
    let failure = host.ask(json!({ "domain": "family", "type": "pinFailure", "state": state }));
    assert_eq!(failure["data"]["lockedUntil"], NOW + 15 * 60_000);
    let stale = json!({ "domain": "family", "type": "pickerStay", "listing": { "profiles": [] }, "stay": { "profileId": "x", "hasPin": false } });
    assert_eq!(
        host.ask(stale)["data"],
        json!({ "state": "stale", "overridesPicker": false, "checked": false })
    );
}

#[test]
fn an_unreadable_intent_is_refused_not_raised() {
    let host = host_at(NOW);
    let reply = host.ask(json!({ "domain": "family", "type": "rightsOf", "role": "boss" }));
    assert_eq!(reply, json!({ "status": "refused", "code": "invalid_intent" }));
}

#[test]
fn the_simplified_parental_control_answers_through_the_door() {
    let host = host_at(NOW);
    let ratings = json!([{ "name": "Tous publics", "score": 0, "subScore": null }, { "name": "12", "score": 12, "subScore": null }, { "name": "16", "score": 16, "subScore": null }]);
    let controls = json!({ "maxParentalRating": 16, "maxParentalSubRating": null, "blockUnratedItems": [], "blockedTags": [], "accessSchedules": [] });
    let age = host.ask(
        json!({ "domain": "family", "type": "parentalAge", "ratings": ratings, "controls": controls, "ceiling": 12 }),
    );
    assert_eq!(age["data"]["current"], json!({ "kind": "choice", "key": "age:16" }));
    // Le plafond (12) est plus strict que le palier retenu (16) : la vue le dit.
    assert_eq!(age["data"]["currentCapped"], true);
    assert_eq!(age["data"]["capped"], json!([false, false, true, true]));
    let libraries = host.ask(
        json!({ "domain": "family", "type": "parentalLibraries", "available": [{ "id": "a", "name": "Films", "collectionType": "movies" }], "allowed": null, "toggle": "a" }),
    );
    assert_eq!(libraries["data"]["toggled"], json!({ "kind": "last" }));
    assert_eq!(libraries["data"]["count"], json!({ "on": 1, "total": 1 }));
    let reminder = json!({
        "overview": { "account": { "personalSession": true, "reviewAccount": false, "hasPin": false }, "family": { "profiles": [] } },
        "hints": { "dismissed": [], "known": ["familyPin"] },
    });
    assert_eq!(
        host.ask(json!({ "domain": "family", "type": "pinReminder", "input": reminder }))["data"],
        json!({ "card": true, "startup": true })
    );
}

#[test]
fn a_profile_session_enters_and_returns_through_the_door() {
    let host = host_at(NOW);
    let keys = json!({ "token": "jeton-moi", "user": "{\"Id\":\"moi\",\"Name\":\"Moi\"}", "deviceId": "appareil" });
    let grant = json!({
        "token": "jeton-lea", "user": { "id": "lea", "name": "Léa" },
        "profile": { "id": "lea", "name": "Léa", "kind": "member", "color": "teal", "imageTag": null, "hasPin": false },
    });
    let entered = host.ask(json!({ "domain": "family", "type": "profileEnter", "keys": keys, "grant": grant }));
    assert_eq!(
        (&entered["status"], &entered["type"]),
        (&json!("ok"), &json!("profileEnter"))
    );
    let writes = entered["data"].as_array().expect("des écritures");
    // La session personnelle part en réserve, puis la session active devient celle du profil.
    assert_eq!(writes[0]["key"], "tentacle_account_session");
    assert_eq!(writes[1], json!({ "key": "tentacle_token", "value": "jeton-lea" }));
    assert_eq!(writes[4], json!({ "key": "tentacle_device_id_jf", "value": null }));
    // Sans session active : refusé, rien n'est écrit.
    let refused = host.ask(json!({ "domain": "family", "type": "profileEnter", "keys": {}, "grant": grant }));
    assert_eq!(
        refused,
        json!({ "status": "refused", "code": "family_profile_session_unavailable" })
    );

    let listing = json!({
        "profiles": [{ "userId": "moi", "hasPin": true, "personal": true }, { "userId": "lea", "hasPin": false }],
        "currentProfileId": "lea", "atLaunch": false, "pickerRequired": true, "account": { "userId": "moi" },
    });
    // Le serveur dit l'appareil dans le profil de Léa, dont l'app garde le jeton : elle reprend.
    let resume = host.ask(json!({ "domain": "family", "type": "pickerLaunch", "listing": listing, "held": { "profileId": "lea" }, "stay": null }));
    assert_eq!(resume["data"]["launch"], "resume");
    // Sans ce jeton : « Qui regarde ? » — jamais le compte rouvert sans son code.
    let picker =
        host.ask(json!({ "domain": "family", "type": "pickerLaunch", "listing": listing, "held": null, "stay": null }));
    assert_eq!(picker["data"]["launch"], "picker");
}

#[test]
fn the_family_settings_screen_reads_one_overview_through_the_door() {
    let host = host_at(NOW);
    let overview = json!({
        "account": { "canOwn": true, "reviewAccount": false, "personalSession": true },
        "switches": { "families": true, "guests": true },
        "family": {
            "role": "owner", "owner": { "userId": "moi", "name": "Damien" }, "pendingInvitations": [],
            "rights": { "manageMembers": true, "createGuests": true, "manageGuests": "all", "manageRoles": true, "manageMinors": true },
            "profiles": [
                { "userId": "moi", "kind": "owner", "hasPin": true, "imageTag": "a" },
                { "userId": "lea", "kind": "member", "hasPin": false, "imageTag": null, "rights": { "createGuests": false }, "parental": null },
                { "userId": "tom", "kind": "guest", "hasPin": false, "imageTag": "b", "createdBy": "moi" },
            ],
        },
        "incoming": [],
    });
    let reply = host.ask(
        json!({ "domain": "family", "type": "overview", "overview": overview, "viewerUserId": "moi", "capabilities": ["family.memberParental"] }),
    );
    assert_eq!((&reply["status"], &reply["type"]), (&json!("ok"), &json!("overview")));
    let data = &reply["data"];
    assert_eq!(
        (&data["viewerRole"], &data["entryShown"], &data["manages"]),
        (&json!("owner"), &json!(true), &json!(true))
    );
    assert_eq!(data["actions"], json!({ "invite": null, "addGuest": null }));
    assert_eq!(
        data["counts"],
        json!({ "profiles": 3, "guests": 1, "members": 1, "pending": 0 })
    );
    // Son propre profil : rien à y régler. Un membre : le retirer, lui permettre de créer des invités,
    // le nommer parent, régler son âge. Un invité : son code, sa suppression.
    assert_eq!(
        data["profiles"][0]["actions"],
        json!({ "pin": false, "remove": false, "right": null })
    );
    assert_eq!(
        data["profiles"][1]["actions"],
        json!({ "pin": false, "remove": true, "right": "createGuests" })
    );
    assert_eq!(
        data["profiles"][1]["roleActions"],
        json!({ "role": true, "roleBlockedByParental": false, "memberParental": true })
    );
    assert_eq!(data["profiles"][1]["promptsResetOffer"], "pinAndPhoto");
    assert_eq!(data["profiles"][1]["simpleEditing"]["age"], true);
    assert_eq!(
        data["profiles"][2]["actions"],
        json!({ "pin": true, "remove": true, "right": null })
    );
    // Un serveur sans Famille : rien ne s'en montre.
    let none = host.ask(json!({ "domain": "family", "type": "overview", "overview": null, "viewerUserId": "moi" }));
    assert_eq!(none["data"], json!(null));
}

#[test]
fn the_device_memories_of_the_family_are_kept_by_the_core() {
    let host = host_at(NOW);
    // « Reproposer » : honorée une fois par profil, la date retenue sur l'appareil.
    let reset = json!({ "domain": "family", "type": "promptsReset", "userId": "lea", "resetAt": "2026-11-12T10:00:00.000Z", "honor": true });
    assert_eq!(host.ask(reset.clone())["data"]["due"], true);
    assert_eq!(
        host.platform.item("tentacle_prompts_reset_seen").as_deref(),
        Some(r#"{"lea":"2026-11-12T10:00:00.000Z"}"#)
    );
    assert_eq!(host.ask(reset)["data"]["due"], false);

    // Le mobile : le dernier profil choisi et le choix de l'appareil, par serveur et par compte.
    let memory = json!({ "serverUrl": "https://tentacle.test/", "accountId": "MOI-1" });
    let stay = json!({ "domain": "family", "type": "mobileSetStay", "serverUrl": memory["serverUrl"], "accountId": memory["accountId"], "stay": { "profileId": "lea", "hasPin": false } });
    assert_eq!(host.ask(stay)["data"], json!({ "profileId": "lea", "hasPin": false }));
    let choice = json!({ "domain": "family", "type": "mobileSetChoice", "serverUrl": memory["serverUrl"], "accountId": memory["accountId"], "choice": "stay" });
    assert_eq!(host.ask(choice)["data"], "stay");
    assert_eq!(
        host.platform.item("tentacle_mobile_profile_stay").as_deref(),
        Some(r#"{"https://tentacle.test|moi1":{"profileId":"lea","hasPin":false}}"#)
    );
    assert_eq!(
        host.platform.item("tentacle_mobile_profile_launch").as_deref(),
        Some(r#"{"https://tentacle.test|moi1":"stay"}"#)
    );
    let listing = json!({
        "profiles": [{ "userId": "moi1", "hasPin": true, "personal": true }, { "userId": "lea", "hasPin": false }],
        "currentProfileId": "lea", "atLaunch": true, "pickerRequired": true, "account": { "userId": "moi1" },
    });
    let launch = host.ask(json!({
        "domain": "family", "type": "mobileLaunch", "listing": listing, "held": { "profileId": "lea" }, "serverUrl": memory["serverUrl"], "accountId": memory["accountId"],
        "capable": false, "gate": { "capable": true, "familyVersion": 2, "offline": false, "hasAccountSession": true },
    }));
    // L'appareil ne propose plus, et retient le profil en cours : il reprend seul.
    assert_eq!(
        (
            &launch["data"]["launch"],
            &launch["data"]["choice"],
            &launch["data"]["proposesAtLaunch"]
        ),
        (&json!("resume"), &json!("stay"), &json!(false))
    );
    assert_eq!(
        launch["data"]["lastPicked"],
        json!({ "profileId": "lea", "hasPin": false })
    );
}
