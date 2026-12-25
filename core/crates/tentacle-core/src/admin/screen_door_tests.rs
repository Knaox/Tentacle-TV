//! Les règles des pages d'administration, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn ask(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "admin", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    let reply = TestHost::new().ask(intent);
    assert_eq!(reply["status"], "ok", "{kind} : {reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("admin"), &json!(kind)));
    reply["data"].clone()
}

#[test]
fn the_addresses_and_the_countries_are_checked_by_the_batch() {
    let options = json!([
        { "code": "DE", "name": "Allemagne", "englishName": "Germany", "providers": 3 },
        { "code": "FR", "name": "France", "englishName": "France", "providers": null },
    ]);
    let found = |query: &str| ask("countrySearch", json!({ "options": options, "query": query }));
    assert_eq!(found("germ"), json!([options[0]]));
    assert_eq!(found("fr")[0]["code"], "FR");
    assert_eq!(
        ask(
            "privateAddresses",
            json!({ "hosts": ["192.168.1.2", "8.8.8.8", "jellyfin"] })
        ),
        json!([true, false, false])
    );
    assert_eq!(
        ask("httpUrls", json!({ "values": ["https://maison.fr", "maison.fr"] })),
        json!([true, false])
    );
    assert_eq!(
        ask("inviteLimits", json!({})),
        json!({ "maxUses": 100, "expiryHours": 720 })
    );
}

#[test]
fn a_dashboard_of_sessions_is_timed_in_one_answer() {
    let second = 10_000_000.0;
    let item = |paused: bool| json!({ "positionTicks": 60.0 * second, "positionAt": 1000, "isPaused": paused, "runTimeTicks": 90.0 * second });
    let positions = ask(
        "livePositions",
        json!({ "items": [item(false), item(true)], "now": 6000 }),
    );
    assert_eq!(positions[0], json!({ "ticks": 65.0 * second, "text": "1:05" }));
    assert_eq!(positions[1]["text"], "1:00");
    assert_eq!(
        ask("tickClocks", json!({ "ticks": [3661.0 * second] })),
        json!(["1:01:01"])
    );
    let button = |phase: &str| {
        ask(
            "sessionButton",
            json!({ "commands": ["Pause", "Unpause"],
            "feedback": { "command": "Pause", "phase": phase, "at": 0 } }),
        )
    };
    assert_eq!((button("waiting"), button("failed")), (json!("busy"), json!("error")));
    assert_eq!(ask("sessionButton", json!({ "commands": ["Stop"] })), json!("idle"));
    assert_eq!(
        ask("reasonTexts", json!({ "reasons": ["VideoCodecNotSupported"] })),
        json!(["Video codec not supported"])
    );
}

#[test]
fn dates_bitrates_and_library_types_are_written_for_the_page() {
    let dates = ask(
        "mediumDates",
        json!({ "instants": [1_790_682_480_000_i64], "locale": "fr", "tzOffsetMinutes": 120 }),
    );
    assert_eq!(dates, json!(["29 sept. 2026, 13:48"]));
    assert_eq!(
        ask("bitrates", json!({ "bits": [8_000_000, 0], "mbps": [2.5] })),
        json!({ "mbps": [8.0, 0.0], "bits": [2_500_000.0] })
    );
    assert_eq!(
        ask(
            "libraryTypeKeys",
            json!({ "collectionTypes": ["Movies", null, "inconnu"] })
        ),
        json!(["movies", null, null])
    );
}

#[test]
fn the_family_section_says_each_right_and_why() {
    let dto = json!({
        "isAdministrator": false, "rights": { "createFamily": "inherit", "createGuests": "deny" },
        "allowed": { "createFamily": true, "createGuests": false },
        "defaults": { "createFamily": true, "createGuests": true },
        "family": { "role": "member", "parent": true, "ownerName": "Léa" }, "requestExtension": true,
    });
    let section = ask("accountFamily", json!({ "dto": dto, "guestRequestsAdmin": true }));
    assert_eq!(
        (&section["editable"], &section["place"]["key"]),
        (&json!(true), &json!("parent"))
    );
    let keys: Vec<&Value> = section["rights"]
        .as_array()
        .expect("des droits")
        .iter()
        .map(|r| &r["key"])
        .collect();
    assert_eq!(
        keys,
        [
            &json!("createFamily"),
            &json!("createGuests"),
            &json!("grantGuestRequests")
        ]
    );
    assert_eq!(
        (&section["rights"][1]["value"], &section["rights"][1]["allowed"]),
        (&json!("deny"), &json!(false))
    );
    assert_eq!(section["choices"], json!(["inherit", "allow", "deny"]));
    assert_eq!(section["summary"][0]["key"], "summaryFamily");
}

#[test]
fn the_octave_section_counts_the_music_it_sees() {
    let libraries = json!([
        { "id": "m", "name": "Musique", "collectionType": "music" },
        { "id": "f", "name": "Films", "collectionType": "movies" },
    ]);
    let rights = json!({ "enableAllFolders": false, "enabledFolders": ["m"], "enableMediaPlayback": true,
        "remoteClientBitrateLimit": 8_000_000 });
    let section = ask(
        "accountOctave",
        json!({ "rights": rights, "libraries": libraries, "access": true }),
    );
    assert_eq!(section["musicLibraries"], json!([libraries[0]]));
    assert_eq!(section["bitrateMbps"], json!(8.0));
    assert_eq!(section["summary"][0]["key"], "octave.summary.access");
    assert_eq!(section["summary"][1]["values"], json!([["count", "1"], ["total", "1"]]));
}
