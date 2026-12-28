//! « Recevoir les versions bêta » par la porte : le choix offert, retenu, relu au démarrage, et
//! l'autre flux lu sans que sa date d'émission passe pour un rejeu.

use serde_json::{Value, json};

use super::desk::{Desk, manifest};

fn start(desk: &Desk, compiled: &str, offered: bool) -> Value {
    desk.ask(
        "start",
        json!({ "current": "1.50.0", "feedChannel": compiled, "platformKey": "macos-arm64",
                "install": { "kind": "selfReplace" }, "enabled": true, "betaOffered": offered }),
    )
}

fn beta(version: &str, issued_at: i64) -> String {
    manifest(version, "minor", json!({ "channel": "beta", "issuedAt": issued_at }))
}

#[test]
fn the_beta_feed_is_chosen_kept_and_read_at_once() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    assert_eq!(start(&desk, "stable", true)["feedChannel"], "stable");
    let view = desk.view();
    assert_eq!((&view["betaOffered"], &view["beta"]), (&json!(true), &json!(false)));
    // La stable lue la première : son émission (100) devient le plancher du rejeu.
    desk.feed(&manifest("1.50.0", "minor", json!({})));
    desk.commands();

    let view = desk.act(json!({ "kind": "setBeta", "on": true }));
    assert_eq!((&view["beta"], &view["check"]), (&json!(true), &json!("checking")));
    assert_eq!(desk.commands(), vec![json!({ "kind": "channel", "channel": "beta" })]);
    // Une bêta émise AVANT la dernière stable n'est pas un rejeu : son flux a son propre plancher.
    let plan = desk.feed(&beta("1.51.0", 60));
    assert_eq!(plan["feedChannel"], "beta");
    assert_eq!(
        (desk.view()["available"].clone(), desk.view()["version"].clone()),
        (json!(true), json!("1.51.0"))
    );
    // Un manifeste stable lu en retard ne compte pas : ce n'est plus le canal lu.
    desk.feed(&manifest("1.52.0", "minor", json!({ "issuedAt": 900 })));
    assert_eq!(desk.view()["version"], "1.51.0");

    // Retenu d'un lancement à l'autre ; remis à la main, rien ne se répète.
    assert_eq!(start(&desk, "stable", true)["feedChannel"], "beta");
    desk.act(json!({ "kind": "setBeta", "on": true }));
    assert_eq!(desk.commands(), Vec::<Value>::new());
    desk.act(json!({ "kind": "setBeta", "on": false }));
    assert_eq!(desk.commands(), vec![json!({ "kind": "channel", "channel": "stable" })]);
    assert_eq!(desk.view()["beta"], false);
}

#[test]
fn a_package_compiled_on_beta_reads_beta_until_told_otherwise() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    assert_eq!(start(&desk, "beta", true)["feedChannel"], "beta");
    assert_eq!(desk.view()["beta"], true);
}

/// Au cran store, le flux `beta` propose le paquet de la stable : compilé `stable`, il doit rester
/// sur la bêta de l'appareil qui l'a reçu, et reconnaître sa sortie, build compris.
#[test]
fn a_beta_installation_stays_on_beta_under_a_stable_package() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    start(&desk, "beta", true);
    assert_eq!(start(&desk, "stable", true)["feedChannel"], "beta");
    assert_eq!(desk.view()["beta"], true);
    // Décochée, la bêta ne revient pas d'elle-même : le choix retenu l'emporte sur le canal compilé.
    desk.act(json!({ "kind": "setBeta", "on": false }));
    assert_eq!(start(&desk, "beta", true)["feedChannel"], "stable");
    assert_eq!(start(&desk, "stable", true)["feedChannel"], "stable");
}

#[test]
fn a_stable_installation_retains_no_channel_by_itself() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    start(&desk, "stable", true);
    // Rien n'a été retenu : un paquet bêta posé ensuite lit bien la bêta.
    assert_eq!(start(&desk, "beta", true)["feedChannel"], "beta");
    // Un canal qui n'offre pas le choix ne retient rien non plus.
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    start(&desk, "beta", false);
    assert_eq!(start(&desk, "stable", true)["feedChannel"], "stable");
}

#[test]
fn where_the_choice_is_not_offered_nothing_moves() {
    let desk = Desk::new(json!({ "kind": "selfReplace" }));
    // Un choix retenu ailleurs (le même stockage) ne s'impose pas à un flux sans frère.
    start(&desk, "stable", true);
    desk.act(json!({ "kind": "setBeta", "on": true }));
    desk.commands();
    assert_eq!(start(&desk, "dev", false)["feedChannel"], "dev");
    let view = desk.act(json!({ "kind": "setBeta", "on": false }));
    assert_eq!((&view["betaOffered"], &view["beta"]), (&json!(false), &json!(false)));
    assert_eq!(desk.commands(), Vec::<Value>::new());
    // Un pilote d'avant (sans `betaOffered`) : rien d'offert.
    assert_eq!(desk.start(json!({ "kind": "selfReplace" }))["feedChannel"], "stable");
    assert_eq!(desk.view()["betaOffered"], false);
}
