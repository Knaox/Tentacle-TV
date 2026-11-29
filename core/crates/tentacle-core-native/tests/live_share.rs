//! LE PARTAGE D'UNE LISTE (REC-41) par la porte, contre le banc : en direct, rien ne se propose ;
//! avec le serveur, le lien de Ma liste et celui des titres likés se créent, leur page publique se
//! lit (bilan, affiches servies par le proxy du serveur SANS jeton — ce que le bureau charge), puis
//! la révocation coupe le lien. Le jeton n'est jamais écrit : seulement sa longueur.

mod live;

use serde_json::{Value, json};

fn community(kind: &str, fields: Value) -> Value {
    let mut intent = fields.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), json!("community"));
    intent.insert("type".to_owned(), json!(kind));
    Value::Object(intent)
}

fn check_list(banc: &live::Banc, likes: bool) {
    let label = if likes { "likés" } else { "Ma liste" };
    let created = live::ok(&community("shareCreate", json!({ "likes": likes })));
    let token = created["token"].as_str().expect("le jeton du lien").to_owned();
    live::report(&format!("{label} : lien créé (jeton de {} caractères)", token.len()));
    let mine = live::ok(&community("shareMine", json!({ "likes": likes })));
    assert_eq!(
        mine["token"].as_str(),
        Some(token.as_str()),
        "{label} : « mon lien » le retrouve"
    );

    let view = live::ok(&community("shareView", json!({ "token": token, "lang": "fr" })));
    assert_eq!(view["kind"], "list", "{label} : une liste");
    assert_eq!(view["listKind"], if likes { "likes" } else { "watchlist" });
    assert!(
        view["ownerUsername"].as_str().is_some_and(|name| !name.is_empty()),
        "{label} : l'auteur est nommé"
    );
    let items = view["items"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        view["total"].as_f64(),
        Some(items.len() as f64),
        "{label} : le bilan compte la liste"
    );
    live::report(&format!(
        "{label} : page publique — {} titres, {} films, {} séries, {} hors du serveur",
        view["total"], view["movies"], view["series"], view["offServer"]
    ));
    // Une affiche de la bibliothèque passe par le proxy du serveur, chargée SANS jeton.
    if let Some(poster) = items
        .iter()
        .filter_map(|item| item["posterUrl"].as_str())
        .find(|url| url.starts_with('/'))
    {
        let reply = live::http::request("GET", &format!("{}{poster}", banc.server), None, None);
        assert_eq!(reply.status, 200, "{label} : l'affiche se charge sans jeton");
        live::report(&format!(
            "{label} : affiche du proxy servie sans jeton ({})",
            reply.status
        ));
    }

    live::ok(&community("shareRevoke", json!({ "likes": likes })));
    let gone = live::ask(&community("shareView", json!({ "token": token, "lang": "fr" })));
    assert_ne!(gone["status"], "ok", "{label} : un lien révoqué ne s'ouvre plus");
    live::report(&format!("{label} : révoqué → {}", live::code(&gone)));
    let mine = live::ok(&community("shareMine", json!({ "likes": likes })));
    assert!(mine["token"].is_null(), "{label} : plus de lien");
}

#[test]
fn a_list_is_shared_with_a_server_and_never_in_direct_mode() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("share", "desktop");
    live::login_direct(&banc, &banc.user, &banc.password);
    let direct = live::ok(&community("shareAccess", json!({})));
    assert_eq!(direct, false, "en direct, « Partager » ne se propose pas");
    live::report("direct : « Partager » ne se propose pas");
    live::ok(&json!({ "domain": "session", "type": "logout" }));

    live::login_server(&banc, &banc.user, &banc.password);
    // Rien ne se propose tant que la configuration du serveur n'a pas répondu (`usePublicSharingAllowed`).
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while live::ok(&json!({ "domain": "capabilities", "type": "features" }))["settled"] != true {
        assert!(
            std::time::Instant::now() < deadline,
            "la configuration du serveur répond"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let allowed = live::ok(&community("shareAccess", json!({})));
    assert_eq!(allowed, true, "avec le serveur du banc, le partage est permis");
    live::report("serveur : « Partager » se propose");
    check_list(&banc, false);
    check_list(&banc, true);
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}
