//! La FAMILLE EN DIRECT (sans serveur Tentacle), par la porte, contre le Jellyfin jetable du banc : un
//! administrateur de Jellyfin (Knaoxadmin) fonde la famille, un compte simple de l'appareil la rejoint, le
//! propriétaire crée un INVITÉ (compte Jellyfin caché, relu chez Jellyfin), lui pose un PIN, puis tout est
//! défait. Un compte simple ne crée pas d'invité. Coupé sans `TENTACLE_LIVE=1` ; demande `BANC_ADMIN_*`.

mod live;

use live::http;
use serde_json::{Value, json};

fn family(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "family", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    let reply = live::ask(&intent);
    live::report(&format!("family/{kind} : {}", live::code(&reply)));
    reply
}

/// Le profil de l'appareil qui porte ce nom (comptes retenus en direct).
fn account_of(name: &str) -> Value {
    let state = live::ok(&json!({ "domain": "accounts", "type": "directState" }));
    let profiles = state["picker"]["profiles"].as_array().cloned().unwrap_or_default();
    profiles.into_iter().find(|p| p["name"] == name).expect("compte retenu")["account"].clone()
}

fn open(name: &str) {
    let opened = live::ask(
        &json!({ "domain": "accounts", "type": "directOpen", "account": account_of(name), "pin": null, "remember": false }),
    );
    assert_eq!(live::code(&opened), "ok", "ouvrir {name}");
}

#[test]
fn a_family_lives_on_jellyfin_without_a_tentacle_server() {
    let Some(banc) = live::banc() else { return };
    let (Ok(admin), Ok(admin_password)) = (std::env::var("BANC_ADMIN_USER"), std::env::var("BANC_ADMIN_PASSWORD"))
    else {
        panic!("BANC_ADMIN_USER / BANC_ADMIN_PASSWORD manquent : sourcer banc/env.sh");
    };
    let _engine = live::Engine::start("family", "tv");
    for (user, password) in [(&admin, &admin_password), (&banc.user, &banc.password)] {
        live::login_direct(&banc, user, password);
        live::ok(
            &json!({ "domain": "accounts", "type": "directRemember", "serverName": "Banc", "serverVersion": "10.11.11" }),
        );
    }

    // 1. Le propriétaire (administrateur de Jellyfin) fonde la famille.
    open(&admin);
    let _ = family("directFamilyDissolve", json!({})); // reste d'un essai coupé
    let view = family("directFamily", json!({}));
    assert_eq!(view["data"]["canFound"], true, "fonder est proposé : {}", view["data"]);
    assert_eq!(live::code(&family("directFamilyFound", json!({}))), "ok");
    let founded = family("directFamily", json!({}));
    live::report(&format!(
        "rôle {} ; source {}",
        founded["data"]["role"], founded["data"]["source"]
    ));

    // 2. Un compte simple de l'appareil la rejoint.
    open(&banc.user);
    let offers = family("directFamily", json!({}));
    live::report(&format!("offres pour {} : {}", banc.user, offers["data"]["joinable"]));
    assert_eq!(
        live::code(&family("directFamilyJoin", json!({ "owner": account_of(&admin) }))),
        "ok"
    );
    let refused_guest = family(
        "directFamilyCreateGuest",
        json!({ "name": "Invité refusé", "lang": "fr" }),
    );
    assert_ne!(
        live::code(&refused_guest),
        "ok",
        "un compte simple ne crée pas d'invité"
    );

    // 3. Le propriétaire crée un invité : un compte Jellyfin CACHÉ, relu chez Jellyfin ; puis son PIN.
    open(&admin);
    assert_eq!(
        live::code(&family(
            "directFamilyCreateGuest",
            json!({ "name": "Invite Recette", "lang": "fr" })
        )),
        "ok"
    );
    let full = family("directFamily", json!({}));
    let profiles = full["data"]["profiles"].as_array().cloned().unwrap_or_default();
    live::report(&format!(
        "profils : {}",
        profiles
            .iter()
            .map(|p| format!(
                "{}({})",
                p["name"].as_str().unwrap_or("?"),
                p["kind"].as_str().unwrap_or("?")
            ))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    assert!(profiles.len() >= 3, "propriétaire, membre, invité : {profiles:?}");
    let guest = profiles
        .iter()
        .find(|p| p["name"] == "Invite Recette")
        .expect("l'invité")
        .clone();
    let guest_id = guest["userId"]
        .as_str()
        .or(guest["id"].as_str())
        .expect("son compte")
        .to_owned();
    let admin_token = std::env::var("BANC_ADMIN_TOKEN").expect("BANC_ADMIN_TOKEN");
    let users = http::get(&format!("{}/Users", banc.jellyfin), Some(&admin_token)).json();
    let hidden = users
        .as_array()
        .and_then(|all| all.iter().find(|u| u["Id"] == guest_id.as_str()))
        .map(|u| u["Policy"]["IsHidden"].clone());
    live::report(&format!("chez Jellyfin, l'invité existe : caché = {hidden:?}"));
    assert_eq!(hidden, Some(json!(true)), "l'invité est un compte Jellyfin caché");
    assert_eq!(
        live::code(&family(
            "directFamilySetGuestPin",
            json!({ "userId": guest_id, "next": "1357" })
        )),
        "ok"
    );

    // 4. Tout se défait : invité retiré (chez Jellyfin aussi), membre retiré, famille dissoute.
    assert_eq!(
        live::code(&family("directFamilyRemoveGuest", json!({ "userId": guest_id }))),
        "ok"
    );
    let after = http::get(&format!("{}/Users", banc.jellyfin), Some(&admin_token)).json();
    let gone = !after
        .as_array()
        .is_some_and(|all| all.iter().any(|u| u["Id"] == guest_id.as_str()));
    live::report(&format!("invité retiré chez Jellyfin : {gone}"));
    let _ = family("directFamilyRemoveMember", json!({ "userId": banc.user_id }));
    assert_eq!(live::code(&family("directFamilyDissolve", json!({}))), "ok");
}
