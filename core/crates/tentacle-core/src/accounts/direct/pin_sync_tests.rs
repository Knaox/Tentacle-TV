//! Le code PIN qui suit le profil d'un appareil à l'autre, par Jellyfin.

use serde_json::{Value, json};

use super::model::{DeviceAccount, LocalPin};
use super::pin_sync::{PinRecord, PinSync, reconcile};
use crate::family::direct::fake_jellyfin::FakeJellyfin;
use crate::host::testing::{TEST_SERVER_ID, TEST_TOKEN, TEST_USER_ID, TestHost};

fn account(pin: Option<&str>, set_at: Option<i64>) -> DeviceAccount {
    DeviceAccount {
        server_id: TEST_SERVER_ID.to_owned(),
        server_url: "https://jellyfin.test".to_owned(),
        user_id: TEST_USER_ID.to_owned(),
        name: "Knaoxtest".to_owned(),
        image_tag: None,
        is_administrator: false,
        added_at: 0,
        last_used_at: 0,
        pin: pin.map(|verifier| LocalPin {
            verifier: verifier.to_owned(),
            attempts: None,
        }),
        pin_set_at: set_at,
        signed_in: true,
    }
}

fn record(verifier: Option<&str>, set_at: i64) -> PinRecord {
    PinRecord {
        v: 1,
        verifier: verifier.map(str::to_owned),
        set_at,
    }
}

#[test]
fn the_most_recent_state_wins() {
    // Jellyfin plus récent : l'appareil prend son code.
    let mut local = account(Some("ancien"), Some(10));
    assert_eq!(reconcile(&mut local, Some(&record(Some("neuf"), 20))), PinSync::Adopted);
    assert_eq!(local.pin.as_ref().map(|pin| pin.verifier.as_str()), Some("neuf"));
    // Retiré ailleurs, plus tard : retiré ici.
    let mut local = account(Some("ancien"), Some(10));
    reconcile(&mut local, Some(&record(None, 30)));
    assert_eq!(local.pin, None);
    // L'appareil plus récent : à écrire chez Jellyfin.
    let mut local = account(Some("neuf"), Some(40));
    assert_eq!(
        reconcile(&mut local, Some(&record(Some("ancien"), 20))),
        PinSync::Push(record(Some("neuf"), 40))
    );
    // Jamais touché nulle part : rien à faire.
    let mut local = account(None, None);
    assert_eq!(reconcile(&mut local, None), PinSync::Same);
}

fn ask(host: &TestHost, intent: Value) -> Value {
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn device(jellyfin: &FakeJellyfin) -> TestHost {
    let host = TestHost::with_direct_session();
    jellyfin.serve(&host);
    ask(&host, json!({ "domain": "accounts", "type": "directRemember" }));
    host
}

#[test]
fn a_pin_set_on_one_device_locks_the_profile_on_another() {
    let jellyfin = FakeJellyfin::default();
    jellyfin.add_user(TEST_USER_ID, "Knaoxtest", false, Some(TEST_TOKEN), "mdp");
    let salon = device(&jellyfin);
    let chambre = device(&jellyfin);
    let me = json!({ "serverId": TEST_SERVER_ID, "userId": TEST_USER_ID });
    let set = ask(
        &salon,
        json!({ "domain": "accounts", "type": "directSetPin", "account": me, "next": "1234" }),
    );
    assert_eq!(set["refusal"], Value::Null);
    // L'empreinte chez Jellyfin, jamais le code.
    let stored = jellyfin.pref(TEST_USER_ID, "pin").expect("le document");
    assert!(
        stored["verifier"]
            .as_str()
            .is_some_and(|verifier| !verifier.contains("1234"))
    );
    // L'autre appareil l'apprend à sa relecture.
    let refreshed = ask(&chambre, json!({ "domain": "accounts", "type": "directRefresh" }));
    assert_eq!(refreshed["picker"]["profiles"][0]["hasPin"], true);
    // Retiré sur la chambre (avec le code actuel), une minute plus tard : retiré au salon.
    chambre.advance(60_000);
    let cleared = ask(
        &chambre,
        json!({ "domain": "accounts", "type": "directSetPin", "account": me, "current": "1234" }),
    );
    assert_eq!(cleared["refusal"], Value::Null);
    let back = ask(&salon, json!({ "domain": "accounts", "type": "directRefresh" }));
    assert_eq!(back["picker"]["profiles"][0]["hasPin"], false);
}
