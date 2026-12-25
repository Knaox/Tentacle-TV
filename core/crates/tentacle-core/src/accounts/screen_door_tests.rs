//! Les règles des écrans du compte, éprouvées PAR LA PORTE.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

fn data(host: &TestHost, intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!((&reply["domain"], &reply["type"]), (&json!("accounts"), &kind));
    reply["data"].clone()
}

#[test]
fn the_entry_is_named_after_who_provides_it() {
    let host = TestHost::new();
    let entry = |pair_tv: Value, quick: Value| {
        data(
            &host,
            json!({ "domain": "accounts", "type": "pairEntry", "pairTv": pair_tv, "quickConnect": quick }),
        )
    };
    let server = entry(json!("tentacle"), Value::Null);
    assert_eq!(
        (&server["menuKey"], &server["codeLength"]),
        (&json!("nav:pairDevice"), &json!(4))
    );
    let direct = entry(json!("jellyfin"), json!("jellyfin"));
    assert_eq!(
        (&direct["kind"], &direct["codeLength"]),
        (&json!("quickConnect"), &json!(6))
    );
    assert_eq!(
        entry(json!("tentacle"), json!("tentacle"))["menuKey"],
        "nav:quickConnect"
    );
    assert_eq!(entry(Value::Null, Value::Null), Value::Null);
    let said = data(
        &host,
        json!({ "domain": "accounts", "type": "quickConnectOutcome", "outcome": "unknownCode" }),
    );
    assert_eq!(said, json!("pairing:quick.unknown"));
}

#[test]
fn the_data_saver_follows_the_setting_then_the_link() {
    let host = TestHost::new();
    let saver = |slow: bool| {
        data(
            &host,
            json!({ "domain": "accounts", "type": "dataSaver", "slowLink": slow }),
        )
    };
    assert_eq!(
        saver(true),
        json!({ "on": true, "stored": null, "key": "tentacle_data_saver" })
    );
    assert_eq!(saver(false)["on"], json!(false));
    host.block_on(host.context().services.store.set("tentacle_data_saver", "off"))
        .expect("le réglage se garde");
    assert_eq!(
        (&saver(true)["on"], &saver(true)["stored"]),
        (&json!(false), &json!("off"))
    );
}
