//! Le domaine par la porte, suite : retour arrière, boutiques et paquets, contrôle manuel.

use std::rc::Rc;

use serde_json::{Value, json};

use super::desk::{Desk, manifest};
use crate::host::testing::TestHost;

#[test]
fn a_rolled_back_version_is_told_once_and_never_offered_again() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    desk.ask("rolledBack", json!({ "version": "1.51.0" }));
    assert_eq!(desk.view()["rolledBack"], "1.51.0");
    desk.feed(&manifest("1.51.0", "critical", json!({})));
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["check"], &view["available"]),
        (&json!("none"), &json!("rolledBack"), &json!(false))
    );
    assert_eq!(desk.act(json!({ "kind": "dismissRollback" }))["rolledBack"], "");
    desk.start(json!({ "kind": "selfReplace" }));
    desk.feed(&manifest("1.51.0", "critical", json!({})));
    assert_eq!(desk.view()["code"], "rolled-back", "retenu d'un lancement à l'autre");
}

#[test]
fn a_store_opens_its_page_and_a_package_says_how() {
    let stores = json!({ "stores": { "mac-app-store": { "version": "1.51.0", "url": "https://apps.example/app" } } });
    let desk = Desk::new(json!({ "kind": "store", "store": "mac-app-store" }));
    let plan = desk.feed(&manifest("1.51.0", "critical", stores));
    assert_eq!(
        (&plan["prepare"], &plan["installOnQuit"]),
        (&Value::Null, &json!(false))
    );
    assert_eq!(
        (desk.view()["prompt"].clone(), desk.view()["action"].clone()),
        (json!("block"), json!("openStore"))
    );
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": "https://apps.example/app" })]
    );

    let desk = Desk::new(json!({ "kind": "packageManager", "format": "deb" }));
    desk.feed(&manifest("1.50.1", "minor", json!({})));
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["action"], &view["install"]["format"]),
        (&json!("propose"), &json!("explain"), &json!("deb"))
    );
    desk.act(json!({ "kind": "install" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": "https://example.org/download" })]
    );
    desk.act(json!({ "kind": "openNotes" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": "https://example.org/notes" })]
    );
}

#[test]
fn the_manual_check_and_the_playback_gate() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    assert_eq!(desk.act(json!({ "kind": "check" }))["check"], "checking");
    assert_eq!(desk.commands(), vec![json!({ "kind": "check" })]);
    desk.feed(&manifest("1.50.0", "minor", json!({})));
    assert_eq!(desk.view()["check"], "upToDate");
    desk.feed(&manifest("1.51.0", "major", json!({ "issuedAt": 200 })));
    desk.progress("ready");
    desk.ask("setPlaying", json!({ "on": true }));
    assert_eq!(desk.view()["code"], "waiting-playback");
    // Une écoute (Octave) commence pendant la vidéo : l'arrêt de l'une ne libère pas les avis.
    desk.ask("setPlaying", json!({ "on": true, "music": true }));
    desk.ask("setPlaying", json!({ "on": false }));
    assert_eq!(desk.view()["code"], "waiting-playback");
    desk.ask("setPlaying", json!({ "on": false, "music": true }));
    assert_eq!(desk.view()["prompt"], "insist");
    // Un moteur éteint (ni flux ni clé compilés) : rien, et le contrôle manuel le dit.
    let off = Desk {
        host: TestHost::new(),
        events: Rc::default(),
    };
    off.ask("start", json!({ "current": "1.50.0", "feedChannel": "stable", "platformKey": "k", "install": { "kind": "selfReplace" }, "enabled": false }));
    assert_eq!(off.act(json!({ "kind": "check" }))["check"], "disabled");
    let refused = off.host.ask(json!({ "domain": "appUpdate", "type": "start", "current": "x", "feedChannel": "s", "platformKey": "k", "install": { "kind": "selfReplace" }, "enabled": true }));
    assert_eq!(
        (&refused["status"], &refused["code"]),
        (&json!("refused"), &json!("bad_version"))
    );
}
