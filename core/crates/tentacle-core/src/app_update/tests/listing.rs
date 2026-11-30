//! La LISTE des boutiques (`updates/store-versions.json`, I-17) : une installation de boutique
//! sans flux signé apprend la version que SA boutique sert, et le bouton ouvre la fiche — à une
//! adresse figée, jamais lue dans le fichier ; hors boutique, la liste ne vaut rien.

use serde_json::{Value, json};

use super::desk::Desk;
use crate::app_update::store_listing::manifest_from_listing;

/// La forme réelle du fichier (blocs `macAppStore`, `microsoftStore`, d'autres à côté).
fn listing(mac: &str, windows: &str) -> String {
    json!({
        "$comment": "…",
        "macAppStore": { "version": mac, "appId": "6760205634",
            "notes": { "fr": "• Le nouveau bureau", "en": "• The new desktop" } },
        "microsoftStore": { "version": windows, "notes": { "fr": "• Windows", "en": "• Windows" } },
        "playMobile": { "version": "9.9.9" },
    })
    .to_string()
}

fn feed_listing(desk: &Desk, text: &str) -> Value {
    desk.ask("feed", json!({ "reading": { "state": "listing", "listing": text } }))
}

#[test]
fn a_mac_app_store_install_is_told_each_new_version_and_the_button_opens_the_app_store() {
    let desk = Desk::new(json!({ "kind": "store", "store": "mac-app-store" }));
    // La boutique sert encore 1.50.0 (en examen, la 1.51.0 n'y est pas) : rien.
    feed_listing(&desk, &listing("1.50.0", "1.50.0"));
    assert_eq!(desk.view()["prompt"], "none");
    // Servie : l'avis paraît, sans rien à préparer ; le bouton ouvre l'App Store.
    let plan = feed_listing(&desk, &listing("1.51.0", "1.50.0"));
    assert_eq!(
        (&plan["prepare"], &plan["installOnQuit"]),
        (&Value::Null, &json!(false))
    );
    let view = desk.view();
    assert_eq!(
        (&view["prompt"], &view["action"]),
        (&json!("propose"), &json!("openStore"))
    );
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": "macappstore://apps.apple.com/app/id6760205634?mt=12" })]
    );
    // Une version de plus : de nouveau l'avis (« à chaque nouvelle version »).
    desk.act(json!({ "kind": "later" }));
    feed_listing(&desk, &listing("1.52.0", "1.50.0"));
    assert_eq!(desk.view()["prompt"], "propose");
}

#[test]
fn quiet_silences_the_listing_and_a_listing_never_blocks() {
    let desk = Desk::new(json!({ "kind": "store", "store": "microsoft-store" }));
    desk.act(json!({ "kind": "setQuiet", "on": true }));
    feed_listing(&desk, &listing("1.50.0", "1.51.0"));
    assert_eq!(desk.view()["prompt"], "none", "« Ne plus m'informer » (H-21) tient");
    desk.act(json!({ "kind": "setQuiet", "on": false }));
    feed_listing(&desk, &listing("1.50.0", "2.0.0"));
    assert_eq!(desk.view()["prompt"], "propose", "jamais d'écran plein par la liste");
    desk.act(json!({ "kind": "install", "route": "/" }));
    assert_eq!(
        desk.commands(),
        vec![json!({ "kind": "open", "url": "ms-windows-store://pdp/?ProductId=9NKHL0T84245" })]
    );
}

#[test]
fn outside_a_store_or_with_a_bad_file_the_listing_offers_nothing() {
    for install in [
        json!({ "kind": "selfReplace" }),
        json!({ "kind": "packageManager", "format": "deb" }),
    ] {
        let desk = Desk::new(install);
        feed_listing(&desk, &listing("9.0.0", "9.0.0"));
        assert_eq!(desk.view()["prompt"], "none");
    }
    let desk = Desk::new(json!({ "kind": "store", "store": "mac-app-store" }));
    for bad in ["pas du json", "{}", r#"{"macAppStore":{"version":"x"}}"#] {
        feed_listing(&desk, bad);
        assert_eq!(desk.view()["prompt"], "none", "{bad}");
    }
}

#[test]
fn the_store_page_is_fixed_here_only_a_numeric_app_id_is_taken_from_the_file() {
    let evil = json!({ "macAppStore": { "version": "1.51.0", "appId": "1/../../evil", "url": "https://evil.test" } });
    let manifest = manifest_from_listing(&evil.to_string(), "mac-app-store", "stable").expect("lu");
    assert_eq!(
        manifest.stores["mac-app-store"].url,
        "macappstore://apps.apple.com/app/id6760205634?mt=12"
    );
    assert!(manifest.assets.is_empty() && manifest.min_version.is_none());
    assert!(manifest_from_listing(&evil.to_string(), "autre-boutique", "stable").is_err());
}
