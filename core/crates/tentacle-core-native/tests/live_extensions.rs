//! Les VUES d'extension (contrat déclaratif, capacité `plugins.views`) par la porte, contre le banc à
//! extensions de la refonte (`127.0.0.1:5421` : Sillon isolée et Vigie installées, faux Jellyseerr) :
//! les pages que la navigation montre, une vue lue, et — en DIRECT — rien (ni page, ni requête à un
//! serveur qui n'existe pas). Coupé sans `TENTACLE_LIVE=1` ; saute si le banc à extensions ne répond pas.

mod live;

use live::http;
use serde_json::{Value, json};

/// Le serveur à extensions (`BANC_EXT_SERVER_URL`, sinon celui de la session `socle`).
fn extensions_server() -> Option<String> {
    let server = std::env::var("BANC_EXT_SERVER_URL").unwrap_or_else(|_| "http://127.0.0.1:5421".to_owned());
    assert!(server.starts_with("http://127.0.0.1:"), "banc LOCAL seulement");
    let health = http::request("GET", &format!("{server}/api/health"), None, None);
    if health.status != 200 {
        live::report("banc à extensions absent (127.0.0.1:5421) : essai sauté");
        return None;
    }
    Some(server)
}

fn pages(platform: &str) -> Value {
    live::ask(&json!({ "domain": "extensions", "type": "viewPages", "lang": "fr", "platform": platform }))
}

#[test]
fn extension_views_are_served_with_a_server_and_absent_in_direct() {
    let Some(banc) = live::banc() else { return };
    let Some(server) = extensions_server() else { return };
    let _engine = live::Engine::start("extensions", "mobile");

    // Avec le serveur à extensions : des pages dessinées par des vues, et une vue qui se lit.
    let with_server = live::Banc { server, ..banc.clone() };
    let session = live::login_server(&with_server, &banc.user, &banc.password);
    assert_eq!(session["mode"], "server");
    // Les capacités du serveur arrivent après la connexion : on relit jusqu'à dix secondes.
    let started = std::time::Instant::now();
    let (listed, entries) = loop {
        let listed = pages("mobile");
        assert_eq!(live::code(&listed), "ok", "viewPages avec un serveur à extensions");
        let entries = listed["data"]["pages"]
            .as_array()
            .or(listed["data"].as_array())
            .cloned()
            .unwrap_or_default();
        if !entries.is_empty() || started.elapsed().as_secs() >= 10 {
            break (listed, entries);
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    };
    live::report(&format!(
        "viewPages (mobile) : {} page(s) après {} ms",
        entries.len(),
        started.elapsed().as_millis()
    ));
    for page in &entries {
        live::report(&format!(
            "page d'extension : {} — {} ({} → {})",
            page["pluginId"], page["label"], page["nav"], page["view"]
        ));
    }
    assert!(
        !entries.is_empty(),
        "aucune page de vue rendue alors que Sillon et Vigie servent des vues : {}",
        listed["data"]
    );
    let first = &entries[0];
    let opened = live::ask(&json!({
        "domain": "extensions", "type": "viewOpen",
        "pluginId": first["pluginId"], "path": first["view"],
        "client": { "lang": "fr", "client": "mobile", "tz": "Europe/Paris", "screen": "phone" },
    }));
    live::report(&format!(
        "viewOpen {} {} : {} — clés {:?}",
        first["pluginId"],
        first["view"],
        live::code(&opened),
        opened["data"]
            .as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>())
    ));
    assert_eq!(live::code(&opened), "ok", "la première vue se lit");

    // En DIRECT : pas de serveur, donc pas d'extension — aucune page, sans erreur réseau.
    live::ok(&json!({ "domain": "session", "type": "logout" }));
    live::login_direct(&banc, &banc.user, &banc.password);
    let direct = pages("mobile");
    let none = direct["data"]["pages"]
        .as_array()
        .or(direct["data"].as_array())
        .is_none_or(Vec::is_empty);
    live::report(&format!(
        "viewPages en direct : {} ({})",
        live::code(&direct),
        if none { "aucune page" } else { "DES PAGES" }
    ));
    assert!(none, "des pages d'extension en direct : {}", direct["data"]);
}
