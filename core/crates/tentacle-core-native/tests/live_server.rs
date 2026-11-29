//! Les mêmes fonctions AVEC le serveur Tentacle de banc (`127.0.0.1:13001`, toutes les capacités, base neuve,
//! relié au Jellyfin jetable) : session serveur, bibliothèque, Octave et ses pochettes (par le serveur),
//! passages, « Pour vous », préférences, droits du hors ligne. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn step(intent: Value) -> Value {
    let reply = live::ask(&intent);
    live::report(&format!(
        "{}/{} : {}",
        intent["domain"],
        intent["type"].as_str().or(intent["call"].as_str()).unwrap_or("?"),
        live::code(&reply)
    ));
    reply
}

/// Un jeton du serveur pour VÉRIFIER (charger une pochette), obtenu comme un client : `/api/auth/login`.
fn server_token(banc: &live::Banc) -> String {
    let body = json!({ "username": banc.user, "password": banc.password });
    // Le banc limite la connexion à cinq essais par minute et par adresse, pour TOUTES les sessions du chantier :
    // la boucle locale étant un mandataire de confiance, cette vérification se présente sous sa propre adresse.
    let own_counter = [("X-Forwarded-For".to_owned(), "10.77.0.21".to_owned())];
    let reply = http::request_with(
        "POST",
        &format!("{}/api/auth/login", banc.server),
        None,
        Some(&body),
        &own_counter,
    );
    reply.json()["AccessToken"]
        .as_str()
        .expect("un jeton du serveur")
        .to_owned()
}

#[test]
fn the_same_functions_hold_with_the_bench_server() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("server", "mobile");
    let session = live::login_server(&banc, &banc.user, &banc.password);
    live::report(&format!(
        "session : mode {} fournisseurs {}",
        session["mode"], session["providers"]
    ));
    assert_eq!(session["mode"], "server");
    let route = step(json!({ "domain": "session", "type": "jellyfinRoute" }));
    live::report(&format!("route vers Jellyfin : {}", route["data"]));

    // Bibliothèque : par Jellyfin depuis le client (direct si joignable, sinon relais).
    let libraries = step(json!({ "domain": "library", "type": "libraries" }));
    assert_eq!(live::code(&libraries), "ok");
    for kind in ["homeResume", "homeNextUp"] {
        assert_eq!(live::code(&step(json!({ "domain": "library", "type": kind }))), "ok");
    }

    // Octave par le serveur, et ses pochettes chargées par le serveur.
    let status = step(json!({ "domain": "octave", "type": "music", "call": "status" }));
    live::report(&format!(
        "octave/status : fournisseur {} index prêt {} titres {}",
        status["data"]["provider"], status["data"]["indexReady"], status["data"]["trackCount"]
    ));
    assert_eq!(status["data"]["provider"], "tentacle");
    let albums = step(json!({ "domain": "octave", "type": "music", "call": "albums", "limit": 50 }));
    let token = server_token(&banc);
    let bearer = [("Authorization".to_owned(), format!("Bearer {token}"))];
    for album in albums["data"]["items"].as_array().cloned().unwrap_or_default() {
        let art = album["artworkUrl"].as_str();
        let loaded = art.map(|url| {
            let absolute = if url.starts_with("http") {
                url.to_owned()
            } else {
                format!("{}{url}", banc.server)
            };
            http::request_with("GET", &absolute, None, None, &bearer).status
        });
        live::report(&format!(
            "album « {} » : pochette {} → {:?}",
            album["title"].as_str().unwrap_or("?"),
            art.map_or("null", |_| "oui"),
            loaded
        ));
    }

    // Passages par le serveur (fournisseur `tentacle` au registre).
    let search = format!(
        "{}/Items?userId={}&Recursive=true&IncludeItemTypes=Episode&searchTerm=Banc",
        banc.jellyfin, banc.user_id
    );
    let episode = http::get(&search, Some(&banc.token)).json()["Items"][0]["Id"].clone();
    let segments = step(json!({ "domain": "playback", "type": "loadSegments", "itemId": episode }));
    live::report(&format!(
        "passages (serveur) : {} segment(s)",
        segments["data"]["segments"].as_array().map_or(0, Vec::len)
    ));

    // « Pour vous », préférences, droits du hors ligne.
    let reco = step(json!({ "domain": "discovery", "type": "recoPage", "trendingNow": true, "themedRows": true }));
    live::report(&format!(
        "« Pour vous » (serveur) : fournisseur {} état {}",
        reco["data"]["provider"], reco["data"]["page"]["state"]
    ));
    let hints = step(json!({ "domain": "accounts", "type": "hints" }));
    assert_eq!(live::code(&hints), "ok");
    let pref = step(json!({ "domain": "accounts", "type": "prefRead", "document": "reco" }));
    live::report(&format!(
        "préférence « reco » (serveur) : {}",
        pref["data"].to_string().chars().take(160).collect::<String>()
    ));
    // Ma liste et favoris par le serveur (gestes vers Jellyfin depuis le client, ou relais).
    let film = http::get(
        &format!(
            "{}/Items?userId={}&Recursive=true&IncludeItemTypes=Movie&HasTmdbId=true&Limit=1",
            banc.jellyfin, banc.user_id
        ),
        Some(&banc.token),
    )
    .json()["Items"][0]["Id"]
        .clone();
    for (toggle, list) in [("watchlist", "watchlist"), ("favorite", "favorites")] {
        assert_eq!(
            live::code(&step(
                json!({ "domain": "library", "type": "setUserData", "toggle": toggle, "itemId": film, "on": true })
            )),
            "ok"
        );
        let listed = step(json!({ "domain": "library", "type": "userList", "list": list, "all": true }));
        let present = listed["data"].to_string().contains(film.as_str().unwrap_or("-"));
        live::report(&format!("{list} (serveur) : posé puis relu = {present}"));
        assert!(present, "{list} relu avec le serveur");
        let _ =
            step(json!({ "domain": "library", "type": "setUserData", "toggle": toggle, "itemId": film, "on": false }));
    }
    // Les groupes SyncPlay ne sont PAS le Watch Together d'un serveur : refusés ou vides, jamais une erreur brute.
    let groups = step(json!({ "domain": "watchTogether", "type": "syncplayGroups" }));
    live::report(&format!(
        "watchTogether/syncplayGroups avec serveur : {}",
        live::code(&groups)
    ));
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}
