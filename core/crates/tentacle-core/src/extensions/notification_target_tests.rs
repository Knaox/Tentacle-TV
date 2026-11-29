//! Où mène une notification d'extension — les cas de `notificationDestination.test.ts`, côté web.
use serde_json::json;

use super::notification_target::destination;
use crate::extensions::pages::registry::ViewPage;

fn page(plugin: &str, nav: &str) -> ViewPage {
    ViewPage {
        plugin_id: plugin.to_owned(),
        plugin_name: plugin.to_owned(),
        nav: nav.to_owned(),
        view: "/views/x".to_owned(),
        label: "x".to_owned(),
        icon: None,
        admin: false,
        primary: true,
        hidden: false,
        platforms: Vec::new(),
    }
}

#[test]
fn an_extension_target_opens_its_page_with_its_params() {
    // Paramètres déjà dans l'ordre alphabétique : le même rendu avec et sans `preserve_order`.
    let pages = [page("ext", "/discover")];
    let target = json!({ "kind": "extension", "pluginId": "ext", "path": "/discover",
        "params": { "find": "Le Seigneur des anneaux", "tab": "requests" } });
    assert_eq!(
        destination("request_status", None, &target, &pages, None).as_deref(),
        Some("/discover?find=Le+Seigneur+des+anneaux&tab=requests")
    );
}

#[test]
fn a_page_this_client_does_not_show_falls_back_to_the_type() {
    // Extension coupée ou page retirée : la route du type (la page des demandes, ici aucune).
    let target = json!({ "kind": "extension", "pluginId": "other", "path": "/discover" });
    assert_eq!(destination("request_status", None, &target, &[], None), None);
    let pages = [page("ext", "/discover"), page("ext", "/discover/requests")];
    assert_eq!(
        destination("request_status", None, &target, &pages, None).as_deref(),
        Some("/discover/requests"),
        "la page des demandes de la première extension qui en publie une"
    );
}

#[test]
fn a_title_opens_its_sheet_when_the_library_has_it_else_its_fallback() {
    let pages = [page("ext", "/discover")];
    let target = json!({ "kind": "title", "mediaType": "movie", "tmdbId": 603,
        "fallback": { "kind": "extension", "pluginId": "ext", "path": "/discover", "params": { "media": "movie:603" } } });
    assert_eq!(
        destination("request_status", None, &target, &pages, Some("abc")).as_deref(),
        Some("/media/abc")
    );
    assert_eq!(
        destination("request_status", None, &target, &pages, None).as_deref(),
        Some("/discover?media=movie%3A603")
    );
}

#[test]
fn without_a_target_the_route_of_the_type_stays() {
    assert_eq!(
        destination("ticket_reply", Some("t1"), &json!(null), &[], None).as_deref(),
        Some("/support?ticketId=t1")
    );
    assert_eq!(
        destination("request_status", None, &json!(null), &[page("ext", "/discover")], None).as_deref(),
        Some("/discover"),
        "sans page des demandes : la première page"
    );
}
