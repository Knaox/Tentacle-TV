use serde_json::{Value, json};

use super::*;
use crate::extensions::pages::registry::read_plugin;
use crate::extensions::views::{ViewSource, read_view_document};
use crate::host::testing::TestHost;
use crate::storage::StorageLocation;

const ME: &str = "http://serveur.test|u1";
const OTHER: &str = "http://serveur.test|u2";
const ELSEWHERE: &str = "http://ailleurs.test|u1";

fn storage() -> Storage {
    Storage::open(&StorageLocation::Memory, 0).expect("base en mémoire")
}

fn state(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

fn count(storage: &Storage, owner: &str) -> i64 {
    let count = "SELECT COUNT(*) FROM extensions_kept_views WHERE owner = ?1";
    storage
        .run(|db| db.query_row(count, [owner], |row| row.get(0)))
        .unwrap()
}

fn plugin() -> PluginViews {
    let raw = json!({ "pluginId": "recettes", "name": "Recettes",
        "navItems": [{ "path": "/recettes" }, { "path": "/admin/plugins/recettes", "admin": true }],
        "views": { "contract": 1,
            "pages": [{ "nav": "/recettes", "view": "/views/hub" }, { "nav": "/admin/plugins/recettes", "view": "/views/admin" }],
            "slots": [{ "place": "home", "view": "/views/slot/home" }, { "place": "search", "view": "/views/slot/search" }] } });
    read_plugin(&raw, "fr").expect("une extension à vues")
}

fn view_with(body: Value, state: Value) -> ViewDocument {
    let raw = json!({ "contract": 1, "title": "Recettes", "state": state, "body": [body] });
    let source = ViewSource {
        plugin_id: "recettes".to_owned(),
        image_hosts: Vec::new(),
    };
    read_view_document(Some(&raw), &source).expect("une vue")
}

#[test]
fn a_view_comes_back_for_its_account_and_its_server_only() {
    let storage = storage();
    assert!(write(&storage, ME, "k", "recettes", r#"{"v":1}"#, 1_000).unwrap());
    assert_eq!(read(&storage, ME, "k", 2_000).unwrap().as_deref(), Some(r#"{"v":1}"#));
    assert_eq!(read(&storage, OTHER, "k", 2_000).unwrap(), None, "un autre compte");
    assert_eq!(read(&storage, ELSEWHERE, "k", 2_000).unwrap(), None, "un autre serveur");
    // La réponse fraîche remplace la précédente.
    assert!(write(&storage, ME, "k", "recettes", r#"{"v":2}"#, 3_000).unwrap());
    assert_eq!(read(&storage, ME, "k", 3_000).unwrap().as_deref(), Some(r#"{"v":2}"#));
    assert_eq!(count(&storage, ME), 1);
}

#[test]
fn an_old_view_is_neither_shown_nor_kept_an_oversized_one_never_enters() {
    let storage = storage();
    assert!(write(&storage, OTHER, "vieille", "recettes", "{}", 0).unwrap());
    assert!(read(&storage, OTHER, "vieille", MAX_AGE_MS).unwrap().is_some());
    assert_eq!(read(&storage, OTHER, "vieille", MAX_AGE_MS + 1).unwrap(), None);
    // N'importe quelle écriture balaie ce qui a passé l'âge, à qui que ce soit.
    assert!(write(&storage, ME, "k", "recettes", "{}", MAX_AGE_MS + 1).unwrap());
    assert_eq!(count(&storage, OTHER), 0);
    assert!(!write(&storage, ME, "grosse", "recettes", &"x".repeat(MAX_BYTES + 1), 0).unwrap());
    assert_eq!(read(&storage, ME, "grosse", 0).unwrap(), None);
}

#[test]
fn a_session_is_bounded_in_views_and_in_bytes() {
    let storage = storage();
    for n in 0..(PER_OWNER + 5) {
        assert!(write(&storage, ME, &format!("v{n:03}"), "recettes", "{}", n).unwrap());
    }
    assert_eq!(count(&storage, ME), PER_OWNER);
    assert_eq!(
        read(&storage, ME, "v000", 100).unwrap(),
        None,
        "les plus anciennes partent"
    );
    assert!(
        read(&storage, ME, &format!("v{:03}", PER_OWNER + 4), 100)
            .unwrap()
            .is_some()
    );
    // Dix vues d'un Mio : huit restent, les plus récentes.
    let big = "x".repeat(MAX_BYTES);
    for n in 0..10 {
        assert!(write(&storage, OTHER, &format!("g{n}"), "recettes", &big, n).unwrap());
    }
    assert_eq!(count(&storage, OTHER), OWNER_BYTES / MAX_BYTES as i64);
    assert_eq!(read(&storage, OTHER, "g1", 100).unwrap(), None);
    assert!(read(&storage, OTHER, "g9", 100).unwrap().is_some());
}

#[test]
fn signing_out_forgets_that_session_and_no_other() {
    let storage = storage();
    assert!(write(&storage, ME, "k", "recettes", "{}", 0).unwrap());
    assert!(write(&storage, OTHER, "k", "recettes", "{}", 0).unwrap());
    forget(&storage, ME).unwrap();
    assert_eq!((count(&storage, ME), count(&storage, OTHER)), (0, 1));
}

#[test]
fn the_key_tells_the_view_its_words_and_its_state() {
    let french = ViewClientContext {
        lang: "fr".to_owned(),
        ..ViewClientContext::default()
    };
    let english = ViewClientContext {
        lang: "en".to_owned(),
        ..ViewClientContext::default()
    };
    let hub = |pairs: &[(&str, &str)], client| key_of("recettes", "/views/hub", &state(pairs), client);
    assert_eq!(
        hub(&[("q", "")], &french),
        hub(&[], &french),
        "vide ou absente : la même vue"
    );
    assert_ne!(hub(&[("tab", "a")], &french), hub(&[("tab", "b")], &french));
    assert_ne!(hub(&[], &french), hub(&[], &english));
    assert_ne!(hub(&[], &french), key_of("autre", "/views/hub", &state(&[]), &french));
}

#[test]
fn settings_and_what_was_typed_never_stay_on_the_device() {
    let plugin = plugin();
    let text = json!({ "kind": "text", "text": "Bonjour" });
    let plain = view_with(text.clone(), json!({}));
    assert!(admitted(&plugin, "/views/hub", &state(&[("tab", "a")]), &plain));
    assert!(admitted(&plugin, "/views/slot/home", &state(&[]), &plain));
    assert!(
        admitted(&plugin, "/views/administres", &state(&[]), &plain),
        "un nom voisin n'est pas la page"
    );
    assert!(!admitted(&plugin, "/views/admin", &state(&[]), &plain));
    assert!(!admitted(&plugin, "/views/admin/user", &state(&[]), &plain));
    assert!(!admitted(
        &plugin,
        "/views/slot/search",
        &state(&[("q", "tarte")]),
        &plain
    ));
    let search = json!({ "kind": "filters", "live": true,
        "sections": [{ "fields": [{ "key": "q", "kind": "search", "label": "Chercher" }] }] });
    let searching = view_with(search, json!({ "q": "tarte" }));
    assert!(!admitted(&plugin, "/views/hub", &state(&[("q", "tarte")]), &searching));
    let idle = ViewDocument {
        state: state(&[]),
        ..searching
    };
    assert!(
        admitted(&plugin, "/views/hub", &state(&[]), &idle),
        "la recherche vide n'est pas une recherche"
    );
}

#[test]
fn only_what_the_registry_reads_of_an_extension_is_kept() {
    let active = json!([{ "pluginId": "recettes", "name": "Recettes", "navItems": [], "views": {}, "config": { "cle": "secrete" } }]);
    let kept = page_facts(&active);
    assert_eq!(
        kept,
        json!([{ "pluginId": "recettes", "name": "Recettes", "navItems": [], "views": {} }])
    );
    assert_eq!(page_facts(&json!({ "error": "x" })), json!([]));
}

#[test]
fn an_answer_that_lands_after_a_change_of_account_is_dropped() {
    let host = TestHost::with_server_session();
    let context = host.context();
    let me = owner(&context).expect("une séance par le serveur");
    keep_view(&context, OTHER, "k", "recettes", "{}");
    assert_eq!(
        count(&context.storage, OTHER),
        0,
        "demandée par un autre : elle n'entre pas"
    );
    keep_view(&context, &me, "k", "recettes", "{}");
    assert_eq!(count(&context.storage, &me), 1);
    // En direct, il n'y a pas d'extension : rien à garder, rien à relire.
    let direct = TestHost::with_direct_session().context();
    assert!(owner(&direct).is_none() && view(&direct, "k").is_none() && pages(&direct).is_none());
}

#[test]
fn a_silent_server_says_nothing_of_its_extensions() {
    let host = TestHost::with_server_session();
    let context = host.context();
    let me = owner(&context).expect("une séance par le serveur");
    let ask =
        |kind: &str| host.ask(json!({ "domain": "extensions", "type": kind, "lang": "fr", "platform": "desktop" }));
    let active = json!([{ "pluginId": "recettes", "name": "Recettes", "navItems": [{ "path": "/recettes" }],
        "views": { "contract": 1, "pages": [{ "nav": "/recettes", "view": "/views/hub" }] } }]);
    keep_pages(&context, &active, &[plugin()]);
    keep_view(&context, &me, "k", "recettes", "{}");
    // Éteint : sa configuration n'a pas répondu. La lecture est REFUSÉE (elle se relancera), rien n'est effacé.
    host.advance(10_000);
    assert_eq!(ask("viewPages")["code"], "server_unavailable");
    assert_eq!(count(&context.storage, &me), 2);
    assert_eq!(ask("viewPagesKept")["data"]["pages"][0]["nav"], "/recettes");
    // Il répond, et ne sait pas servir de vues : ce qu'on gardait ne vaut plus.
    let config = r#"{"version":"1.40.0","capabilities":[]}"#;
    host.http.json(crate::host::HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    assert_eq!(ask("viewPages")["data"], json!([]));
    assert_eq!(count(&context.storage, &me), 1, "la liste vide, aucune vue");
}

#[test]
fn a_view_that_completes_its_state_is_kept_once_under_what_was_asked() {
    use crate::host::HttpMethod;
    let host = TestHost::with_server_session();
    let context = host.context();
    let me = owner(&context).expect("une séance par le serveur");
    let config = r#"{"version":"1.60.0","capabilities":["plugins.views"]}"#;
    host.http.json(HttpMethod::Get, "/api/config", 200, config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    let active = r#"[{"pluginId":"recettes","name":"Recettes","navItems":[{"path":"/recettes"}],
        "views":{"contract":1,"pages":[{"nav":"/recettes","view":"/views/hub"}]}}]"#;
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, active);
    let sheet = |words: &str| {
        json!({ "contract": 1, "title": "Tarte", "refreshMs": 5_000, "state": { "id": "7", "part": "1" },
            "body": [{ "kind": "text", "text": words }] })
        .to_string()
    };
    let path = "/api/plugins/recettes/views/fiche";
    host.http.json(HttpMethod::Get, path, 200, &sheet("hier"));
    let asked = json!({ "pluginId": "recettes", "path": "/views/fiche", "state": { "id": "7" }, "client": { "lang": "fr", "client": "desktop" } });
    let ask = |kind: &str| {
        let mut intent = asked.clone();
        intent["domain"] = json!("extensions");
        intent["type"] = json!(kind);
        host.ask(intent)
    };
    ask("viewWatch");
    host.advance(1_000);
    assert!(host.http.last().is_some_and(|sent| !sent.url.contains("part=")));
    host.http.json(HttpMethod::Get, path, 200, &sheet("aujourd'hui"));
    host.advance(6_000);
    assert!(
        host.http.last().is_some_and(|sent| sent.url.contains("part=1")),
        "sa relecture redit l'état déclaré"
    );
    assert_eq!(count(&context.storage, &me), 2, "la liste des pages, et UNE fiche");
    assert_eq!(ask("viewKept")["data"]["body"][0]["text"], "aujourd'hui");
}
