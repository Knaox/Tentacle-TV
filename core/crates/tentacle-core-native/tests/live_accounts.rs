//! Comptes EN DIRECT, par la porte, contre le Jellyfin jetable du banc : les comptes retenus sur l'appareil
//! (« Qui regarde ? » sans serveur), le PIN local (poser, refuser un faux, ouvrir, retirer), les préférences
//! du compte gardées CHEZ JELLYFIN (relues dans `DisplayPreferences`), et la portée que le catalogue des
//! réglages annonce, en direct puis avec le serveur. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn accounts(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "accounts", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ask(&intent)
}

fn profiles() -> Vec<Value> {
    let state = accounts("directState", json!({}));
    state["data"]["picker"]["profiles"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

#[test]
fn direct_accounts_pins_and_preferences_live_where_they_say() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("accounts", "tv");

    // 1. Deux comptes sur le même appareil : « Qui regarde ? » sans serveur.
    for (user, password) in [(&banc.user, &banc.password), (&banc.second_user, &banc.second_password)] {
        live::login_direct(&banc, user, password);
        let remembered = accounts(
            "directRemember",
            json!({ "serverName": "Banc", "serverVersion": "10.11.11" }),
        );
        live::report(&format!(
            "accounts/directRemember ({user}) : {}",
            live::code(&remembered)
        ));
    }
    let shown = profiles();
    live::report(&format!(
        "profils de l'appareil : {}",
        shown
            .iter()
            .map(|p| p["name"].as_str().unwrap_or("?"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    assert!(shown.len() >= 2, "les deux comptes retenus : {shown:?}");

    // 2. Le PIN local du second compte : posé, un faux refusé, le bon ouvre, puis retiré.
    let second = shown
        .iter()
        .find(|p| p["name"] == banc.second_user.as_str())
        .expect("le second compte")
        .clone();
    let account = second["account"].clone();
    let set = accounts(
        "directSetPin",
        json!({ "account": account, "next": "2468", "current": null }),
    );
    let has_pin = set["data"]["picker"]["profiles"].as_array().and_then(|all| {
        all.iter()
            .find(|p| p["account"] == account)
            .map(|p| p["hasPin"].clone())
    });
    live::report(&format!(
        "accounts/directSetPin : {} (refus {}, hasPin {has_pin:?}, PIN local dispo {})",
        live::code(&set),
        set["data"]["refusal"],
        set["data"]["localPinAvailable"]
    ));
    assert_eq!(live::code(&set), "ok");
    // On ouvre d'abord le PREMIER compte (sans PIN) : le profil visé n'est plus celui qui est ouvert.
    let first = shown
        .iter()
        .find(|p| p["name"] == banc.user.as_str())
        .expect("le premier compte")["account"]
        .clone();
    assert_eq!(
        live::code(&accounts(
            "directOpen",
            json!({ "account": first, "pin": null, "remember": false })
        )),
        "ok"
    );
    let wrong = accounts(
        "directOpen",
        json!({ "account": account, "pin": "0000", "remember": false }),
    );
    let after_wrong = live::ok(&json!({ "domain": "session", "type": "current" }));
    live::report(&format!(
        "PIN faux : {} (refus {}, signIn {}) → session au nom de {}",
        live::code(&wrong),
        wrong["data"]["refusal"],
        wrong["data"]["signIn"],
        after_wrong["userName"]
    ));
    // Le refus est porté par la réponse elle-même (`refusal`), l'état restant lisible.
    assert!(
        live::code(&wrong) != "ok" || !wrong["data"]["refusal"].is_null(),
        "un faux PIN n'ouvre pas : {wrong}"
    );
    let still = live::ok(&json!({ "domain": "session", "type": "current" }));
    assert_ne!(
        still["userName"],
        banc.second_user.as_str(),
        "un faux PIN n'a pas ouvert le profil"
    );
    let right = accounts(
        "directOpen",
        json!({ "account": account, "pin": "2468", "remember": false }),
    );
    live::report(&format!("PIN juste : {}", live::code(&right)));
    assert_eq!(live::code(&right), "ok");
    let current = live::ok(&json!({ "domain": "session", "type": "current" }));
    assert_eq!(
        current["userName"],
        banc.second_user.as_str(),
        "le profil ouvert est la session"
    );
    let removed = accounts(
        "directSetPin",
        json!({ "account": account, "next": null, "current": "2468" }),
    );
    live::report(&format!("PIN retiré : {}", live::code(&removed)));

    // 3. Une préférence du compte, gardée CHEZ JELLYFIN (relue sans le moteur).
    let hint = accounts("setHint", json!({ "hint": "trailerHelp", "dismissed": true }));
    live::report(&format!("accounts/setHint : {}", live::code(&hint)));
    assert_eq!(live::code(&hint), "ok");
    let prefs = http::get(
        &format!(
            "{}/DisplayPreferences/tentacle?userId={}&client=tentacle",
            banc.jellyfin, banc.second_user_id
        ),
        Some(&banc.second_token),
    )
    .json();
    let kept = prefs["CustomPrefs"]
        .as_object()
        .map(|all| all.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    live::report(&format!("chez Jellyfin, CustomPrefs : {kept:?}"));
    assert!(
        kept.iter().any(|key| key.starts_with("tentacle.")),
        "la préférence est gardée par Jellyfin"
    );
    let _ = accounts("setHint", json!({ "hint": "trailerHelp", "dismissed": false }));

    // 4. La portée RÉELLE (`settingScopes`) : en direct, puis avec le serveur.
    let direct = real_scopes();
    live::ok(&json!({ "domain": "session", "type": "logout" }));
    live::login_server(&banc, &banc.user, &banc.password);
    let server = real_scopes();
    let (Some(direct), Some(server)) = (direct, server) else {
        live::report("accounts/settingScopes : intention ABSENTE — portée seulement statique (catalogue)");
        panic!("la portée affichée n'est pas calculée d'après le fournisseur réel (settingScopes absente)");
    };
    let shown = |map: &Value, id: &str| {
        map[id]["scope"]
            .as_str()
            .unwrap_or(if map[id]["available"] == false { "absent" } else { "?" })
            .to_owned()
    };
    for id in ["stillWatching", "recoPersonalized", "theme", "familyProfiles"] {
        live::report(&format!(
            "portée « {id} » : direct {} ; serveur {}",
            shown(&direct, id),
            shown(&server, id)
        ));
    }
    let server_only: Vec<&String> = direct
        .as_object()
        .map(|all| {
            all.iter()
                .filter(|(id, v)| v["available"] == false && server[id.as_str()]["available"] == true)
                .map(|(id, _)| id)
                .collect()
        })
        .unwrap_or_default();
    live::report(&format!(
        "réglages du serveur seulement (absents en direct) : {server_only:?}"
    ));
    assert_eq!(
        shown(&direct, "stillWatching"),
        "account",
        "en direct, gardé par Jellyfin : « Compte »"
    );
    assert!(
        !server_only.is_empty(),
        "en direct, ce que seul le serveur sait faire disparaît"
    );
}

/// `settingScopes` (réglage → portée réelle), ou `None` si le moteur ne la connaît pas.
fn real_scopes() -> Option<Value> {
    let reply = accounts("settingScopes", json!({ "ids": null }));
    (live::code(&reply) == "ok").then(|| reply["data"].clone())
}
