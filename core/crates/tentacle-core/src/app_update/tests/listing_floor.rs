//! Le PLANCHER de la liste des boutiques (`minVersion` d'un bloc, 06/12, axe `win-maj`) : la seule
//! façon de dire « obligatoire » à une installation du Microsoft Store, qui n'a pas de flux signé.
//! `desktop.yml` le pose dès la soumission ; l'écran plein ne paraît qu'une fois la boutique SERVANT
//! une version qui le lève (le veilleur change `version` à la mise en ligne), et n'attend pas la fin
//! d'une lecture. Sans plancher, la liste ne bloque jamais (`listing.rs`).

use serde_json::{Value, json};

use super::desk::Desk;

const WINDOWS_PAGE: &str = "ms-windows-store://pdp/?ProductId=9NKHL0T84245";

/// La forme réelle du fichier : le bloc `microsoftStore` (avec ou sans plancher), le bloc macOS à côté.
fn listing(served: &str, floor: Option<&str>) -> String {
    let mut windows = json!({ "version": served, "notes": { "fr": "• Windows", "en": "• Windows" } });
    if let Some(floor) = floor {
        windows["minVersion"] = json!(floor);
    }
    json!({
        "$comment": "…",
        "macAppStore": { "version": "1.50.0", "appId": "6760205634" },
        "microsoftStore": windows,
    })
    .to_string()
}

fn feed_listing(desk: &Desk, text: &str) -> Value {
    desk.ask("feed", json!({ "reading": { "state": "listing", "listing": text } }))
}

fn windows_store() -> Value {
    json!({ "kind": "store", "store": "microsoft-store" })
}

/// Une installation du Microsoft Store qui tourne `current`.
fn windows_at(current: &str) -> Desk {
    let desk = Desk::new(windows_store());
    desk.ask(
        "start",
        json!({ "current": current, "feedChannel": "stable", "platformKey": "windows-x86_64-zip",
                "install": windows_store(), "enabled": true }),
    );
    desk
}

fn prompt_and_code(desk: &Desk) -> (Value, Value) {
    let view = desk.view();
    (view["prompt"].clone(), view["code"].clone())
}

#[test]
fn a_floor_blocks_a_windows_store_install_once_the_store_serves_it() {
    let desk = windows_at("1.50.0");
    // Posé à la soumission, la boutique sert encore 1.50.0 (certification en cours) : rien.
    feed_listing(&desk, &listing("1.50.0", Some("1.51.0")));
    assert_eq!(prompt_and_code(&desk), (json!("none"), json!("up-to-date")));
    // Servie (le veilleur a changé `version`) : l'écran plein, sans « Plus tard », rien à préparer.
    let plan = feed_listing(&desk, &listing("1.51.0", Some("1.51.0")));
    assert_eq!(
        (&plan["prepare"], &plan["installOnQuit"]),
        (&Value::Null, &json!(false))
    );
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["level"], &view["action"], &view["code"]),
        (
            &json!("block"),
            &json!("mandatory"),
            &json!("openStore"),
            &json!("below-min")
        )
    );
    assert_eq!(
        (&view["canPostpone"], &view["version"]),
        (&json!(false), &json!("1.51.0"))
    );
    // « Plus tard » n'y peut rien ; le bouton ouvre la fiche du Microsoft Store, à son adresse figée.
    desk.act(json!({ "kind": "later" }));
    assert_eq!(desk.view()["prompt"], "block");
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(desk.commands(), vec![json!({ "kind": "open", "url": WINDOWS_PAGE })]);
}

#[test]
fn the_mandatory_screen_does_not_wait_for_playback_but_a_normal_notice_does() {
    let desk = windows_at("1.50.0");
    desk.ask("setPlaying", json!({ "on": true }));
    feed_listing(&desk, &listing("1.51.0", None));
    assert_eq!(prompt_and_code(&desk), (json!("none"), json!("waiting-playback")));
    // La même version, obligatoire : l'écran paraît PENDANT la lecture (la couche la ferme, `settle`).
    feed_listing(&desk, &listing("1.51.0", Some("1.51.0")));
    assert_eq!(prompt_and_code(&desk), (json!("block"), json!("below-min")));
}

#[test]
fn the_next_normal_release_keeps_the_floor() {
    // La 1.52.0, normale, part ; le plancher 1.51.0 reste dans le bloc.
    let text = listing("1.52.0", Some("1.51.0"));
    let passed = windows_at("1.51.0");
    feed_listing(&passed, &text);
    assert_eq!(prompt_and_code(&passed), (json!("propose"), json!("normal")));
    // L'appareil qui a manqué l'obligatoire reste bloqué jusqu'à la passer.
    let missed = windows_at("1.50.0");
    feed_listing(&missed, &text);
    assert_eq!(prompt_and_code(&missed), (json!("block"), json!("below-min")));
}

#[test]
fn a_floor_the_store_does_not_serve_yet_never_blocks() {
    // En retard d'une version normale, plancher posé mais pas encore servi : l'avis insiste, sans bloquer.
    let desk = windows_at("1.49.0");
    feed_listing(&desk, &listing("1.50.0", Some("1.51.0")));
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["code"], &view["canPostpone"]),
        (&json!("insist"), &json!("store-pending"), &json!(true))
    );
    // Un plancher illisible est ignoré : l'avis normal reste, jamais d'écran plein.
    for bad in ["1.51", "x", ""] {
        let desk = windows_at("1.50.0");
        feed_listing(&desk, &listing("1.51.0", Some(bad)));
        assert_eq!(prompt_and_code(&desk), (json!("propose"), json!("normal")), "{bad}");
    }
}

#[test]
fn the_mac_app_store_has_its_own_floor() {
    // 25/12 : `desktop.yml` pose aussi `macAppStore.minVersion` (job `mac-floor`), dès l'envoi à l'examen.
    let text = |served: &str| {
        json!({ "macAppStore": { "version": served, "appId": "6760205634", "minVersion": "1.60.0" } }).to_string()
    };
    let mac = Desk::new(json!({ "kind": "store", "store": "mac-app-store" }));
    mac.ask(
        "start",
        json!({ "current": "1.52.0", "feedChannel": "stable", "platformKey": "",
                "install": { "kind": "store", "store": "mac-app-store" }, "enabled": true }),
    );
    feed_listing(&mac, &text("1.52.0"));
    assert_eq!(
        prompt_and_code(&mac),
        (json!("none"), json!("up-to-date")),
        "l'examen n'est pas fini"
    );
    feed_listing(&mac, &text("1.60.0"));
    assert_eq!(prompt_and_code(&mac), (json!("block"), json!("below-min")));
    assert_eq!(mac.view()["action"], "openStore");
}

#[test]
fn a_floor_speaks_only_to_its_own_store() {
    // Le plancher du bloc `microsoftStore` ne dit rien à une installation de l'App Store.
    let text = json!({
        "macAppStore": { "version": "1.51.0", "appId": "6760205634" },
        "microsoftStore": { "version": "1.51.0", "minVersion": "1.51.0" },
    })
    .to_string();
    let mac = Desk::new(json!({ "kind": "store", "store": "mac-app-store" }));
    feed_listing(&mac, &text);
    assert_eq!(prompt_and_code(&mac), (json!("propose"), json!("normal")));
    // Hors boutique, la liste ne vaut toujours rien, plancher ou pas.
    let own = Desk::new(json!({ "kind": "selfReplace" }));
    feed_listing(&own, &text);
    assert_eq!(own.view()["prompt"], "none");
}
