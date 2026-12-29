//! La liste des extensions d'un téléphone et où mène un lien, par la porte. Une extension à vues, une qui n'a qu'une page web,
//! une qui n'a que des vues ; un serveur d'avant, un serveur muet.

use serde_json::{Value, json};

use super::landing::read_href;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

pub(super) const ACTIVE: &str = r#"[
 {"pluginId":"ext-a","name":"Atelier — la maison","hasBundle":true,"configEnabled":true,"tab":{"icon":"compass"},
  "titles":{"state":"/titles/state"},
  "navItems":[{"path":"/atelier","icon":"✦","platforms":["web","mobile"],"labels":{"fr":"Atelier","en":"Workshop"}},
              {"path":"/atelier/caché","icon":"list","platforms":["mobile"],"hidden":true,"labels":{"fr":"Caché"}},
              {"path":"/admin/plugins/ext-a","admin":true,"platforms":["web"]}],
  "views":{"contract":1,"pages":[{"nav":"/atelier","view":"/views/hub","badge":"/views/badge"},{"nav":"/atelier/caché","view":"/views/secret"}],
           "slots":[{"place":"home","view":"/views/slot/home"}]}},
 {"pluginId":"ext-web","name":"Page d'avant","hasBundle":true,"configEnabled":true,
  "navItems":[{"path":"/avant","icon":"globe","platforms":["web","mobile"],"labels":{"en":"Before"}},{"path":"/web","platforms":["web"]}]},
 {"pluginId":"ext-off","name":"Éteinte","hasBundle":true,"configEnabled":false,"navItems":[{"path":"/off","platforms":["mobile"]}]}]"#;

/// Un serveur qui relaie les vues (`views`), ou un serveur d'avant.
pub(super) fn server(views: bool) -> TestHost {
    let host = TestHost::with_server_session();
    let capabilities = if views { r#"["plugins.views"]"# } else { "[]" };
    let config = format!(r#"{{"version":"1.50.0","capabilities":{capabilities}}}"#);
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    host
}

pub(super) fn ask(host: &TestHost, kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("extensions"));
    intent.insert("type".to_owned(), json!(kind));
    host.ask(Value::Object(intent))
}

fn list(host: &TestHost) -> Value {
    ask(host, "extensionList", json!({ "lang": "fr" }))["data"].clone()
}

#[test]
fn the_list_holds_the_extensions_with_views_and_those_without() {
    let host = server(true);
    let list = list(&host);
    assert_eq!(list["established"], true);
    assert_eq!(
        list["tab"],
        json!({ "visible": true, "label": null, "icon": null, "many": true })
    );
    let names: Vec<&Value> = list["plugins"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["name"])
        .collect();
    assert_eq!(
        names,
        ["Atelier", "Page d'avant"],
        "le nom court, dans l'ordre du serveur, l'éteinte n'y est pas"
    );
    let first = &list["plugins"][0];
    assert_eq!(first["icon"], "compass");
    assert_eq!(
        first["sections"].as_array().map(Vec::len),
        Some(1),
        "la page masquée n'est pas une rubrique"
    );
    assert_eq!(first["sections"][0]["id"], "ext-a:/atelier");
    assert_eq!(
        first["sections"][0]["icon"], "compass",
        "l'icône d'un ancien manifeste a un nom"
    );
    assert_eq!(first["sections"][0]["view"]["view"], "/views/hub");
    let web = &list["plugins"][1]["sections"];
    assert_eq!(
        web.as_array().map(Vec::len),
        Some(1),
        "une page du web seul n'est pas ici"
    );
    assert_eq!((&web[0]["label"], &web[0]["view"]), (&json!("Before"), &Value::Null));
    let ids: Vec<&Value> = list["pages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["id"])
        .collect();
    assert_eq!(
        ids,
        ["ext-a:/atelier", "ext-a:/atelier/caché", "ext-web:/avant"],
        "un lien ouvre la masquée"
    );
    assert_eq!(list["webCode"], json!(["ext-web"]));
    assert_eq!(list["titles"], "ext-a");
}

#[test]
fn a_server_from_before_has_no_views_and_says_so() {
    let host = server(false);
    let list = list(&host);
    assert_eq!(list["established"], true);
    assert_eq!(list["plugins"][0]["sections"][0]["view"], Value::Null);
    assert_eq!(list["webCode"], json!(["ext-a", "ext-web"]));
}

#[test]
fn a_silent_server_proves_nothing() {
    let host = server(true);
    list(&host);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 502, "");
    let refused = ask(&host, "extensionList", json!({ "lang": "fr" }));
    assert_eq!(refused["status"], "refused", "{refused}");
    // Ce que l'appareil a gardé montre les vues ; la page web d'une extension, elle, n'est pas établie.
    let kept = ask(&host, "extensionListKept", json!({ "lang": "fr" }))["data"].clone();
    assert_eq!(kept["established"], false);
    assert_eq!(
        kept["tab"],
        json!({ "visible": true, "label": "Atelier", "icon": "compass", "many": false })
    );
    assert_eq!(kept["webCode"], json!([]));
}

#[test]
fn a_configuration_that_failed_at_start_is_asked_again() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/config", 502, "");
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, ACTIVE);
    assert_eq!(
        ask(&host, "extensionList", json!({ "lang": "fr" }))["code"],
        "server_unavailable"
    );
    let config = r#"{"version":"1.50.0","capabilities":["plugins.views"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    assert_eq!(list(&host)["plugins"][0]["sections"][0]["view"]["view"], "/views/hub");
}

#[test]
fn without_a_server_there_is_no_extension() {
    let host = TestHost::with_direct_session();
    let list = list(&host);
    assert_eq!(
        (&list["established"], &list["tab"]["visible"]),
        (&json!(true), &json!(false))
    );
    assert!(
        host.http
            .requests()
            .iter()
            .all(|request| !request.url.contains("/api/plugins"))
    );
}

#[test]
fn the_tab_counts_what_its_pages_declare() {
    let host = server(true);
    host.http.json(
        HttpMethod::Get,
        "/api/plugins/ext-a/views/badge",
        200,
        r#"{"badge":{"label":"3"}}"#,
    );
    let counts = ask(&host, "extensionCounts", json!({ "lang": "fr" }));
    assert_eq!(
        counts["data"],
        json!({ "total": 3, "byPlugin": { "ext-a": 3 }, "againMs": 60_000 }),
        "{counts}"
    );
}

fn landing(host: &TestHost, fields: Value) -> Value {
    let mut fields = fields;
    fields["client"] = json!({ "lang": "fr", "client": "mobile" });
    ask(host, "viewLanding", fields)
}

const HUB: &str = r#"{"contract":1,"title":"Atelier","body":[{"kind":"divider"}]}"#;
const HUB_OPENS: &str = r#"{"contract":1,"title":"Atelier","body":[{"kind":"divider"}],"open":{"path":"/views/plat","params":{"id":"7"},"as":"page"}}"#;

#[test]
fn a_link_leads_to_the_view_its_page_wants_to_open() {
    let host = server(true);
    host.http
        .json(HttpMethod::Get, "/api/plugins/ext-a/views/hub", 200, HUB_OPENS);
    let landed = landing(&host, json!({ "pluginId": "ext-a", "path": "/atelier?plat=7" }));
    assert_eq!(landed["data"]["kind"], "view", "{landed}");
    assert_eq!(landed["data"]["path"], "/views/plat");
    assert_eq!(landed["data"]["state"], json!({ "id": "7" }));
    assert_eq!(landed["data"]["under"]["nav"], "/atelier");
    let asked = host.http.last().map(|request| request.url).unwrap_or_default();
    assert!(
        asked.contains("plat=7"),
        "la page est lue dans l'état du lien : {asked}"
    );
}

#[test]
fn a_title_the_library_does_not_have_opens_where_its_extension_says() {
    let host = server(true);
    let states = r#"{"items":{"movie:603":{"page":{"label":"Voir","href":"/atelier?plat=le+pain%20%C3%A9pais"}}}}"#;
    host.http
        .json(HttpMethod::Get, "/api/plugins/ext-a/titles/state", 200, states);
    host.http
        .json(HttpMethod::Get, "/api/plugins/ext-a/views/hub", 200, HUB);
    let landed = landing(&host, json!({ "title": "movie:603" }));
    assert_eq!(landed["data"]["path"], "/views/hub", "{landed}");
    assert_eq!(landed["data"]["state"], json!({ "plat": "le pain épais" }));
    let nobody = landing(&host, json!({ "title": "movie:604" }));
    assert_eq!(nobody["code"], "view_not_found");
}

#[test]
fn a_page_without_a_view_opens_on_the_web_only_once_the_server_said_so() {
    let host = server(true);
    let landed = landing(
        &host,
        json!({ "pluginId": "ext-web", "path": "/avant", "state": { "a": "b c" } }),
    );
    assert_eq!(
        landed["data"],
        json!({ "kind": "web", "pluginId": "ext-web", "path": "/avant", "query": "?a=b+c" })
    );
    host.http.json(HttpMethod::Get, "/api/plugins/active", 502, "");
    let silent = landing(&host, json!({ "pluginId": "ext-web", "path": "/avant" }));
    assert_eq!(silent["status"], "refused", "{silent}");
}

#[test]
fn an_address_is_read_like_the_browser_reads_it() {
    let (path, state) = read_href("/recettes?plat=a%26b&mot=le+pain&vide=&%zz=1");
    assert_eq!(path, "/recettes");
    let pairs: Vec<(&str, &str)> = state
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    assert_eq!(pairs, [("%zz", "1"), ("mot", "le pain"), ("plat", "a&b"), ("vide", "")]);
}
