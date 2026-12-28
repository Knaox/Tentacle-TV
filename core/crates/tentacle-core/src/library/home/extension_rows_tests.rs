//! La rangée d'une extension, PAR LA PORTE : des réglages (`homeRowsEditor`, `homeRowsSave`) à l'accueil
//! (`homeRows`), face à un serveur qui garde sa place, et à un serveur d'avant.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const ACTIVE: &str = r#"[{"pluginId":"recettes","name":"Recettes","navItems":[{"path":"/recettes"}],
  "views":{"contract":1,"pages":[{"nav":"/recettes","view":"/views/hub"}],"slots":[{"place":"home","view":"/views/slot/home"}]}}]"#;
const VIEWS: &str = r#"{"Items":[{"Id":"films","Name":"Films","CollectionType":"movies"}]}"#;

/// Un serveur qui garde la mise en page comme le vrai : sans `extensionRows` dans un PUT, les siennes restent.
fn server(capabilities: &[&str]) -> (TestHost, Rc<RefCell<Value>>) {
    server_where(capabilities, true)
}

/// `chosen` : le compte a déjà réglé son accueil ; sinon, la première écriture en fait un choix.
fn server_where(capabilities: &[&str], chosen: bool) -> (TestHost, Rc<RefCell<Value>>) {
    let chosen = Cell::new(chosen);
    let host = TestHost::with_server_session();
    let catalog = json!([{ "key": "resume", "enabled": true }, { "key": "watchlist", "enabled": true }]);
    let kept = Rc::new(RefCell::new(
        json!({ "heroMode": "resume", "heroFixedItemId": null, "cardDensity": "normal", "rows": catalog }),
    ));
    let (drawer, config) = (
        kept.clone(),
        json!({ "version": "1.60.0", "capabilities": capabilities }).to_string(),
    );
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        let body = match path.split('?').next().unwrap_or_default() {
            "/api/config" => config.clone(),
            "/api/plugins/active" => ACTIVE.to_owned(),
            "/api/plugins/recettes/views/slot/home" => {
                json!({ "contract": 1, "title": "Mes recettes", "body": [{ "kind": "text", "text": "Tarte" }] })
                    .to_string()
            }
            "/api/preferences/home-layout" if request.method == HttpMethod::Put => {
                let mut sent: Value = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).ok()?;
                if sent.get("extensionRows").is_none()
                    && let Some(before) = drawer.borrow().get("extensionRows")
                {
                    sent["extensionRows"] = before.clone();
                }
                *drawer.borrow_mut() = sent;
                chosen.set(true);
                r#"{"ok":true}"#.to_owned()
            }
            "/api/preferences/home-layout" => {
                json!({ "stored": chosen.get(), "catalog": catalog, "layout": *drawer.borrow() }).to_string()
            }
            path if path.ends_with("/Views") => VIEWS.to_owned(),
            _ => return None,
        };
        Some(Ok(json_response(200, &body)))
    });
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.settle();
    (host, kept)
}

fn editor(host: &TestHost) -> Vec<Value> {
    let reply = host.ask(json!({ "domain": "accounts", "type": "homeRowsEditor", "lang": "fr" }));
    reply["data"].as_array().cloned().unwrap_or_else(|| panic!("{reply}"))
}

fn save(host: &TestHost, rows: &[Value]) -> Value {
    let visible: Vec<Value> = (rows.iter())
        .map(|row| json!({ "key": row["key"], "enabled": row["enabled"] }))
        .collect();
    host.ask(json!({ "domain": "accounts", "type": "homeRowsSave", "visible": visible, "lang": "fr" }))
}

fn home(host: &TestHost) -> (Vec<String>, Value) {
    let reply = host.ask(json!({ "domain": "library", "type": "homeRows" }));
    let rows = reply["data"]["rows"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("{reply}"));
    let keys = rows.iter().filter_map(|row| row["key"].as_str().map(str::to_owned));
    (keys.collect(), reply["data"]["extensionsOff"].clone())
}

const BOTH: [&str; 2] = ["plugins.views", "home.extensionRows"];

#[test]
fn it_is_a_row_like_the_others_named_by_its_extension() {
    let (host, kept) = server(&BOTH);
    let mut rows = editor(&host);
    let last = rows.last().cloned().expect("des rangées");
    assert_eq!(
        (&last["key"], &last["enabled"]),
        (&json!("extension:recettes"), &json!(true))
    );
    assert_eq!(last["title"], "Mes recettes — Recettes");
    // Personne ne l'a réglée : l'accueil n'en dit rien, elle vient après toutes les autres.
    assert_eq!(
        home(&host),
        (
            vec!["resume".into(), "watchlist".into(), "library:films".into()],
            json!([])
        )
    );

    // Montée en deuxième.
    let moved = rows.pop().expect("la rangée");
    rows.insert(1, moved);
    let saved = save(&host, &rows);
    assert_eq!(saved["data"][1]["title"], "Mes recettes — Recettes", "{saved}");
    let wanted = json!([{ "key": "extension:recettes", "enabled": true, "after": "resume" }]);
    assert_eq!(kept.borrow()["extensionRows"], wanted);
    let plain = kept.borrow()["rows"].to_string();
    assert!(!plain.contains("extension:"), "jamais parmi les autres : {plain}");
    let order = ["resume", "extension:recettes", "watchlist", "library:films"].map(str::to_owned);
    assert_eq!(home(&host).0, order);

    // Éteinte : l'accueil sait qu'elle l'est (elle ne revient pas au bout).
    rows[1]["enabled"] = json!(false);
    save(&host, &rows);
    let (shown, off) = home(&host);
    assert!(!shown.contains(&"extension:recettes".to_owned()));
    assert_eq!(off, json!(["recettes"]));
    assert_eq!(editor(&host)[1]["enabled"], false);
}

#[test]
fn another_setting_leaves_it_where_it_is() {
    let (host, kept) = server(&BOTH);
    let mut rows = editor(&host);
    rows.rotate_right(1);
    save(&host, &rows);
    let placed = kept.borrow()["extensionRows"].clone();
    assert_eq!(placed[0]["after"], Value::Null, "elle ouvre la liste");
    // La taille des cartes, le bandeau : la mise en page entière s'écrit, sans elles.
    let layout =
        json!({ "heroMode": "reco", "heroFixedItemId": null, "cardDensity": "large", "rows": kept.borrow()["rows"] });
    let saved = host.ask(json!({ "domain": "library", "type": "homeLayoutSave", "layout": layout }));
    assert_eq!(saved["data"], true, "{saved}");
    assert_eq!(kept.borrow()["extensionRows"], placed);
    assert_eq!(home(&host).0[0], "extension:recettes");
}

#[test]
fn a_server_of_before_never_hears_of_it_and_the_device_keeps_it() {
    let (host, kept) = server(&["plugins.views"]);
    let before = kept.borrow().clone();
    let mut rows = editor(&host);
    let last = rows.last().expect("des rangées");
    assert_eq!(
        (&last["key"], &last["onDevice"]),
        (&json!("extension:recettes"), &json!(true))
    );
    assert_eq!(rows[0].get("onDevice"), None, "les autres sont au compte");

    // Montée en tête : l'accueil la montre là, le compte n'est pas touché.
    rows.rotate_right(1);
    let saved = save(&host, &rows);
    assert_eq!(saved["data"][0]["key"], "extension:recettes", "{saved}");
    assert_eq!(home(&host).0[0], "extension:recettes");
    assert_eq!(*kept.borrow(), before, "aucune écriture au compte");

    // Éteinte : elle quitte l'accueil et le reste.
    rows[0]["enabled"] = json!(false);
    save(&host, &rows);
    let (shown, off) = home(&host);
    assert!(!shown.contains(&"extension:recettes".to_owned()) && off == json!(["recettes"]));
    assert_eq!(*kept.borrow(), before);

    // Une autre rangée réglée, elle, s'écrit au compte — sans un mot de celle-ci.
    rows[1]["enabled"] = json!(false);
    save(&host, &rows);
    assert!(kept.borrow().get("extensionRows").is_none());
    assert_eq!(kept.borrow()["rows"][0], json!({ "key": "resume", "enabled": false }));
    assert_eq!(editor(&host)[0]["enabled"], false);
}

#[test]
fn the_choice_of_the_device_passes_to_the_account_once() {
    let (host, kept) = server(&BOTH);
    let user = crate::host::testing::TEST_USER_ID.replace('-', "").to_ascii_lowercase();
    let key = format!("tentacle_home_extension_rows:{user}");
    let device = json!([{ "key": "extension:recettes", "enabled": false, "after": "resume" }]);
    let context = host.context();
    let stored = device.to_string();
    host.block_on(async { context.services.store.set(&key, &stored).await })
        .expect("posé");

    assert_eq!(home(&host).1, json!(["recettes"]), "il vaut dès le premier accueil");
    host.settle();
    assert_eq!(kept.borrow()["extensionRows"], device);
    let left = host
        .block_on(async { context.services.store.get(&key).await })
        .expect("lu");
    assert_eq!(left, None, "l'appareil ne le garde plus");
    assert_eq!(home(&host).1, json!(["recettes"]));
}

/// La taille des cartes, ou le bandeau, depuis les réglages d'un téléphone.
fn set(host: &TestHost, setting: &str, value: &str) -> Value {
    let change = json!({ "setting": setting, "value": value });
    host.ask(json!({ "domain": "accounts", "type": "handheldHomeSet", "change": change }))
}

#[test]
fn a_phone_sets_the_banner_the_size_and_the_rows_on_any_server() {
    for capabilities in [&BOTH[..], &["plugins.views"], &[]] {
        let (host, kept) = server(capabilities);
        assert_eq!(set(&host, "density", "large")["data"]["density"], "large");
        assert_eq!(set(&host, "hero", "random")["data"]["hero"], "random");
        let mut rows = editor(&host);
        rows[1]["enabled"] = json!(false);
        rows.swap(0, 2);
        let saved = save(&host, &rows);
        assert_eq!(saved["data"][2]["key"], "resume", "{saved}");
        let kept = kept.borrow();
        assert_eq!(
            (&kept["cardDensity"], &kept["heroMode"]),
            (&json!("large"), &json!("random"))
        );
        assert_eq!(kept["rows"][1], json!({ "key": "watchlist", "enabled": false }));
        assert_eq!(home(&host).0[..2], ["library:films", "resume"]);
    }
}

#[test]
fn the_first_setting_of_an_account_moves_no_row() {
    let (host, kept) = server_where(&BOTH, false);
    let before = home(&host).0;
    assert_eq!(before, ["resume", "library:films", "watchlist"]);
    set(&host, "density", "large");
    assert_eq!(home(&host).0, before, "{}", kept.borrow());
}

#[test]
fn two_settings_changed_at_once_are_both_kept() {
    let (host, kept) = server(&BOTH);
    let mut rows = editor(&host);
    rows[0]["enabled"] = json!(false);
    host.http.latency(&host.time, 80);
    let visible: Vec<Value> = (rows.iter())
        .map(|row| json!({ "key": row["key"], "enabled": row["enabled"] }))
        .collect();
    for intent in [
        json!({ "domain": "accounts", "type": "homeRowsSave", "visible": visible, "lang": "fr" }),
        json!({ "domain": "accounts", "type": "handheldHomeSet", "change": { "setting": "density", "value": "compact" } }),
        json!({ "domain": "accounts", "type": "handheldHomeSet", "change": { "setting": "hero", "value": "random" } }),
    ] {
        let core = host.core();
        host.spawn(async move {
            core.dispatch(&intent.to_string()).await;
        });
    }
    host.advance(5_000);
    let kept = kept.borrow();
    assert_eq!(kept["rows"][0], json!({ "key": "resume", "enabled": false }));
    assert_eq!(
        (&kept["cardDensity"], &kept["heroMode"]),
        (&json!("compact"), &json!("random"))
    );
}
