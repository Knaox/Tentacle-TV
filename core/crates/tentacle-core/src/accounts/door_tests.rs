//! Le rail, les avatars et l'accès du compte par la PORTE.

use serde_json::json;

use crate::family::testing::host_at;
use crate::host::testing::{TEST_USER_ID, TestHost};

#[test]
fn the_rail_of_the_session_profile_is_read_and_written_by_the_core() {
    let host = TestHost::with_direct_session();
    host.platform
        .set_item("tentacle_webos_rail", "{\"masquees\":[\"favorites\"]}");
    host.platform
        .set_item("tentacle_tv_rail_libraries", &json!({ TEST_USER_ID: 3 }).to_string());
    let reply = host
        .ask(json!({ "domain": "accounts", "type": "rail", "action": { "kind": "toggle", "entryKey": "library:a" } }));
    assert_eq!((&reply["status"], &reply["type"]), (&json!("ok"), &json!("rail")));
    // L'identité active est le compte de la session ; son premier geste écrit SON entrée.
    assert_eq!(
        reply["data"]["active"],
        json!({ "masquees": ["favorites", "library:a"], "order": [], "setupDone": false, "identity": TEST_USER_ID })
    );
    assert_eq!(reply["data"]["changed"], true);
    assert_eq!(
        host.platform.item("tentacle_tv_rail_profiles").as_deref(),
        Some(format!("{{\"{TEST_USER_ID}\":{{\"masquees\":[\"favorites\",\"library:a\"]}}}}").as_str())
    );
    // La disposition d'appareil (celle que la LG lit) n'a pas bougé.
    assert_eq!(
        host.platform.item("tentacle_webos_rail").as_deref(),
        Some("{\"masquees\":[\"favorites\"]}")
    );
    // Trois bibliothèques vues, préconfiguration pas faite : elle reste à proposer.
    assert_eq!(
        (&reply["data"]["libraryCount"], &reply["data"]["setupPending"]),
        (&json!(3), &json!(true))
    );
    let read = host.ask(json!({ "domain": "accounts", "type": "rail", "action": { "kind": "read" } }));
    assert_eq!(
        (&read["data"]["changed"], &read["data"]["active"]["masquees"]),
        (&json!(false), &json!(["favorites", "library:a"]))
    );
    // Sans session : la disposition d'appareil, comme avant.
    let nobody = TestHost::new();
    nobody
        .platform
        .set_item("tentacle_webos_rail", "{\"masquees\":[\"forYou\"]}");
    let device = nobody.ask(json!({ "domain": "accounts", "type": "rail", "action": { "kind": "read" } }));
    assert_eq!(
        device["data"]["active"],
        json!({ "masquees": ["forYou"], "order": [], "setupDone": false, "identity": null })
    );

    let input = json!({ "identity": "lea", "setupDone": false, "libraries": null, "online": true, "waitedMs": 100 });
    let setup = host.ask(json!({ "domain": "accounts", "type": "railSetup", "input": input }));
    assert_eq!(
        setup["data"],
        json!({ "status": "wait", "latch": { "identity": "lea", "status": "wait" } })
    );
    let profiles = json!([{ "userId": "lea", "kind": "owner" }, { "userId": "tom", "kind": "member" }]);
    let targets =
        host.ask(json!({ "domain": "accounts", "type": "railSetupTargets", "profiles": profiles, "identity": "lea" }));
    assert_eq!(targets["data"], json!(["tom"]));
}

#[test]
fn the_avatar_invitation_remembers_its_subjects_on_the_device() {
    let host = host_at(0);
    let troupe = host.ask(json!({ "domain": "accounts", "type": "avatars" }));
    assert_eq!(troupe["data"]["characters"].as_array().map(Vec::len), Some(36));
    assert_eq!(
        troupe["data"]["characters"][0],
        json!({ "id": "huit", "collection": "abyss", "tone": "#65bfcd", "temperament": "wiggle" })
    );
    let context = json!({ "eligible": true, "subjectId": "lea", "canChangePhoto": true, "online": true, "hasPhoto": false, "busy": false });
    let invite = json!({ "domain": "accounts", "type": "avatarInvite", "context": context });
    assert_eq!(host.ask(invite.clone())["data"], true);
    // Une fois invitée, Léa ne l'est plus sur cet appareil : la liste est gardée par le cœur.
    host.platform.set_item("tentacle_avatar_invite_seen", "[\"tom\"]");
    let invited =
        host.ask(json!({ "domain": "accounts", "type": "avatarInvited", "subjectId": "lea", "invited": true }));
    assert_eq!(invited["data"], json!({ "invited": ["lea", "tom"] }));
    assert_eq!(
        host.platform.item("tentacle_avatar_invite_seen").as_deref(),
        Some("[\"lea\",\"tom\"]")
    );
    assert_eq!(host.ask(invite.clone())["data"], false);
    // Un tour nouveau oublie, une fois, les sujets déjà invités.
    let round = host.ask(json!({ "domain": "accounts", "type": "avatarInviteRound", "round": 2 }));
    assert_eq!(round["data"]["forgot"], true);
    assert_eq!(host.platform.item("tentacle_avatar_invite_round").as_deref(), Some("2"));
    assert_eq!(host.ask(invite)["data"], true);
    assert_eq!(
        host.ask(json!({ "domain": "accounts", "type": "avatarInviteRound", "round": 2 }))["data"]["forgot"],
        false
    );
}

#[test]
fn the_account_access_reads_the_host_clock_and_the_given_zone() {
    // Jeudi 12/11/2026, 15 h UTC : 16 h à Paris — hors d'une plage 17 h → 21 h.
    let host = host_at(1_794_495_600_000);
    let policy = json!({ "readable": true, "isDisabled": false, "accessSchedules": [{ "dayOfWeek": "Weekday", "startHour": 17, "endHour": 21 }] });
    let zone = json!({ "offsetMinutes": 60 });
    let reply = host.ask(json!({ "domain": "accounts", "type": "accessOf", "policy": policy, "zone": zone }));
    assert_eq!(reply["data"]["access"]["state"], "outsideSchedule");
    // La plage s'ouvre dans une heure : c'est là que l'accès bascule.
    assert_eq!(
        reply["data"]["access"]["nextOpening"].as_f64(),
        Some(1_794_499_200_000.0)
    );
    assert_eq!(reply["data"]["nextChange"].as_f64(), Some(1_794_499_200_000.0));
    let view = host
        .ask(json!({ "domain": "accounts", "type": "accessView", "blocked": reply["data"]["access"], "zone": zone }));
    assert_eq!(view["data"]["variant"], "outsideSchedule");
    assert_eq!(view["data"]["reopening"]["kind"], "today");
    assert_eq!(
        view["data"]["lines"],
        json!([{ "day": "Weekday", "start": 1020.0, "end": 1260.0 }])
    );
    let refusal = host.ask(json!({ "domain": "accounts", "type": "accessRefusal", "body": { "error": "account_access", "state": "disabled", "lockedOut": true } }));
    assert_eq!(
        refusal["data"]["blocked"],
        json!({ "state": "disabled", "lockedOut": true })
    );
}
