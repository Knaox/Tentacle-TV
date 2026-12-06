//! Le domaine par la PORTE : le pilote dit ce qu'il constate et reçoit son plan, les
//! écrans lisent la vue et disent le geste ; l'appareil retient ce qu'il faut.

use serde_json::{Value, json};

use super::super::memory::{MEMORY_KEY, QUIET_KEY};
use super::desk::{Desk, manifest};

#[test]
fn a_normal_update_is_prepared_proposed_and_relaunches_on_the_button() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    assert_eq!(desk.view()["check"], "idle");
    let plan = desk.feed(&manifest("1.50.1", "minor", json!({})));
    assert_eq!(plan["prepare"]["version"], "1.50.1");
    assert_eq!(
        (plan["prepare"]["sha256"].as_str().map(str::len), &plan["installOnQuit"]),
        (Some(64), &json!(true))
    );
    // L'avis paraît dès la lecture du flux, et dit que la copie se prépare (05/12).
    assert_eq!(
        (
            desk.view()["prompt"].clone(),
            desk.view()["check"].clone(),
            desk.view()["code"].clone()
        ),
        (json!("propose"), json!("available"), json!("preparing"))
    );
    desk.progress("ready");
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["level"], &view["action"]),
        (&json!("propose"), &json!("normal"), &json!("install"))
    );
    assert_eq!(
        (&view["version"], &view["notes"]["en"], &view["hasNotesPage"]),
        (&json!("1.50.1"), &json!("• New"), &json!(true))
    );
    // L'avis a paru : retenu pour les PROCHAINS lancements, pas effacé sous les yeux.
    assert_eq!(desk.act(json!({ "kind": "shown" }))["prompt"], "propose");
    assert!(
        desk.host
            .platform
            .item(MEMORY_KEY)
            .is_some_and(|text| text.contains(r#""seenNormal":"1.50.1""#))
    );
    desk.commands();
    // Le bouton : poser et relancer, sur l'écran où l'on était.
    desk.act(json!({ "kind": "install", "route": "/library/films" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "apply", "route": "/library/films" })]
    );
    // Au lancement suivant, la même normale ne s'annonce plus.
    desk.start(json!({ "kind": "selfReplace" }));
    desk.feed(&manifest("1.50.1", "minor", json!({})));
    desk.progress("ready");
    assert_eq!(desk.view()["code"], "normal-seen");
}

#[test]
fn the_button_pressed_early_relaunches_as_soon_as_the_copy_is_ready() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    desk.feed(&manifest("1.51.0", "critical", json!({})));
    let blocked = desk.view();
    assert_eq!(
        (&blocked["prompt"], &blocked["reason"]["fr"]),
        (&json!("block"), &json!("Faille corrigée"))
    );
    desk.ask("progress", json!({ "phase": "downloading", "progress": 0.4 }));
    let waiting = desk.act(json!({ "kind": "install", "route": "/watch/42" }));
    assert_eq!(
        (&waiting["installing"], &waiting["progress"]),
        (&json!(true), &json!(0.4))
    );
    assert!(
        desk.commands().is_empty(),
        "rien à poser tant que la copie n'est pas prête"
    );
    desk.progress("ready");
    // Une lecture ne reprend jamais seule : la route d'un lecteur n'est pas rouverte.
    assert_eq!(desk.commands(), vec![json!({ "kind": "apply", "route": "" })]);
    // Un échec lève la demande et le blocage : pas de relance surprise plus tard.
    desk.act(json!({ "kind": "install", "route": "/a" }));
    desk.ask("progress", json!({ "phase": "failed", "retrying": true }));
    let failed = desk.view();
    assert_eq!(
        (&failed["prompt"], &failed["code"], &failed["installing"]),
        (&json!("insist"), &json!("mandatory-waiting"), &json!(false))
    );
    desk.commands();
    desk.act(json!({ "kind": "install", "route": "/a" }));
    assert_eq!(desk.commands(), vec![json!({ "kind": "retry" })]);
}

#[test]
fn later_and_the_setting_are_kept_by_the_device() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    desk.feed(&manifest("1.51.0", "major", json!({})));
    desk.progress("ready");
    assert_eq!(desk.view()["prompt"], "insist");
    assert_eq!(desk.act(json!({ "kind": "later" }))["code"], "important-snoozed");
    desk.host.advance(24 * 60 * 60 * 1000);
    assert_eq!(desk.view()["prompt"], "insist", "le rappel revient le lendemain");
    // Le réglage : écrit sur l'appareil, sans effet sur une importante.
    let quiet = desk.act(json!({ "kind": "setQuiet", "on": true }));
    assert_eq!((&quiet["quiet"], &quiet["prompt"]), (&json!(true), &json!("insist")));
    assert_eq!(desk.host.platform.item(QUIET_KEY).as_deref(), Some("1"));
    desk.start(json!({ "kind": "selfReplace" }));
    assert_eq!(desk.view()["quiet"], true, "relu au lancement suivant");
    desk.feed(&manifest("1.50.1", "minor", json!({})));
    desk.progress("ready");
    assert_eq!(
        (desk.view()["prompt"].clone(), desk.view()["available"].clone()),
        (json!("none"), json!(true))
    );
    desk.act(json!({ "kind": "setQuiet", "on": false }));
    assert_eq!(desk.host.platform.item(QUIET_KEY), None);
    assert_eq!(desk.view()["prompt"], "propose");
}

#[test]
fn a_failed_or_replayed_check_never_blocks_and_never_unblocks() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    // Sans réseau, flux mal signé, manifeste illisible : l'app s'ouvre.
    for reading in [
        json!({ "state": "unreachable" }),
        json!({ "state": "refused", "code": "bad_signature" }),
    ] {
        let plan = desk.ask("feed", json!({ "reading": reading }));
        assert_eq!(
            (&plan["prepare"], desk.view()["prompt"].clone()),
            (&Value::Null, json!("none"))
        );
    }
    assert_eq!(desk.view()["check"], "refused");
    desk.feed("{");
    assert_eq!(
        (desk.view()["prompt"].clone(), desk.view()["check"].clone()),
        (json!("none"), json!("refused"))
    );
    // Un manifeste vérifié bloque ; un contrôle qui échoue ensuite ne change rien.
    desk.feed(&manifest("1.51.0", "critical", json!({ "issuedAt": 500 })));
    desk.ask("feed", json!({ "reading": { "state": "unreachable" } }));
    assert_eq!(desk.view()["prompt"], "block");
    // Un manifeste REJOUÉ (plus ancien) ne remplace pas celui qu'on tient…
    desk.feed(&manifest("1.50.0", "minor", json!({ "issuedAt": 400 })));
    assert_eq!(desk.view()["prompt"], "block");
    // … et, au lancement suivant, il est refusé d'après la mémoire de l'appareil : rien ne bloque.
    desk.start(json!({ "kind": "selfReplace" }));
    desk.feed(&manifest("1.52.0", "critical", json!({ "issuedAt": 400 })));
    assert_eq!(
        (desk.view()["prompt"].clone(), desk.view()["code"].clone()),
        (json!("none"), json!("stale-manifest"))
    );
    // Le verdict « obligatoire » ne se retient pas : relancé sans réseau, l'app s'ouvre.
    desk.start(json!({ "kind": "selfReplace" }));
    desk.ask("feed", json!({ "reading": { "state": "unreachable" } }));
    assert_eq!(
        (desk.view()["prompt"].clone(), desk.view()["check"].clone()),
        (json!("none"), json!("offline"))
    );
}
