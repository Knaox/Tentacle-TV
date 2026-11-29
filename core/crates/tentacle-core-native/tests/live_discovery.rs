//! La découverte EN DIRECT, par la porte, contre le Jellyfin jetable du banc : « Pour vous » calculé par le
//! moteur depuis Jellyfin (après quelques goûts posés : favoris et vus), « Ne plus me proposer » (le titre
//! écarté ne revient pas), et la vérification DIFFÉRÉE des nouveautés (les notifications du direct).
//! Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn discovery(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "discovery", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ask(&intent)
}

/// Les clés des titres d'une page « Pour vous » (toutes rangées confondues).
fn keys(page: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for row in page["rows"].as_array().cloned().unwrap_or_default() {
        for item in row["items"].as_array().cloned().unwrap_or_default() {
            if let Some(key) = item["key"]
                .as_str()
                .or(item["id"].as_str())
                .or(item["itemKey"].as_str())
            {
                found.push(key.to_owned());
            }
        }
    }
    found
}

/// Retire du rangement de Jellyfin la liste des titres écartés par les rejeux d'avant (banc jetable).
fn forget_dismissed(banc: &live::Banc) {
    let url = format!(
        "{}/DisplayPreferences/tentacle?userId={}&client=tentacle",
        banc.jellyfin, banc.user_id
    );
    let mut prefs = http::get(&url, Some(&banc.token)).json();
    let removed = prefs["CustomPrefs"]
        .as_object_mut()
        .and_then(|all| all.remove("tentacle.reco-dismissed"))
        .is_some();
    if removed {
        let reply = http::request("POST", &url, Some(&banc.token), Some(&prefs));
        live::report(&format!("titres écartés d'avant retirés du banc : {}", reply.status));
    }
}

#[test]
fn direct_discovery_recommends_dismisses_and_checks_additions() {
    let Some(banc) = live::banc() else { return };
    // Le banc rendu à son état : cet essai écarte un titre (« Ne plus me proposer ») à chaque passage, et la
    // liste des titres écartés vit chez Jellyfin (préférences du compte, `tentacle.reco-dismissed`) — sans
    // cette remise à zéro, au bout de quelques rejeux il ne reste plus rien à proposer (vécu le 14/11).
    forget_dismissed(&banc);
    let _engine = live::Engine::start("discovery", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);

    // Des goûts : trois films qui ont une identité TMDB (la clé d'un titre, en direct comme au serveur), deux vus.
    let search = format!(
        "{}/Items?userId={}&Recursive=true&IncludeItemTypes=Movie&HasTmdbId=true&SortBy=SortName&Limit=5",
        banc.jellyfin, banc.user_id
    );
    let seeds: Vec<String> = http::get(&search, Some(&banc.token)).json()["Items"]
        .as_array()
        .map(|all| {
            all.iter()
                .filter_map(|item| item["Id"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    assert!(seeds.len() >= 3, "des films à aimer");
    for (index, id) in seeds.iter().take(3).enumerate() {
        live::ok(
            &json!({ "domain": "library", "type": "setUserData", "toggle": "favorite", "itemId": id, "on": true }),
        );
        if index < 2 {
            live::ok(
                &json!({ "domain": "library", "type": "setUserData", "toggle": "played", "itemId": id, "on": true }),
            );
        }
    }

    let first = discovery("recoPage", json!({ "trendingNow": false, "themedRows": true }));
    live::report(&format!("discovery/recoPage : {}", live::code(&first)));
    assert_eq!(live::code(&first), "ok", "{first}");
    assert_eq!(
        first["data"]["provider"], "jellyfin",
        "calculé depuis Jellyfin en direct"
    );
    let page = &first["data"]["page"];
    let rows = page["rows"].as_array().cloned().unwrap_or_default();
    live::report(&format!(
        "« Pour vous » : état {} ; {} rangée(s) : {}",
        page["state"],
        rows.len(),
        rows.iter()
            .map(|r| format!(
                "{}({})",
                r["key"].as_str().or(r["kind"].as_str()).unwrap_or("?"),
                r["items"].as_array().map_or(0, Vec::len)
            ))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    live::report(&format!(
        "page : clés {:?}",
        page.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>())
    ));
    live::report(&format!(
        "page (début) : {}",
        page.to_string().chars().take(400).collect::<String>()
    ));
    let before = keys(page);
    assert!(!before.is_empty(), "des titres proposés : {page}");

    // « Ne plus me proposer » : le premier titre écarté ne revient pas.
    let dropped = before[0].clone();
    let feedback = discovery(
        "recoFeedback",
        json!({ "itemKey": dropped, "action": "not_interested" }),
    );
    live::report(&format!("discovery/recoFeedback : {}", live::code(&feedback)));
    assert_eq!(live::code(&feedback), "ok");
    let again = discovery("recoPage", json!({ "trendingNow": false, "themedRows": true }));
    let after = keys(&again["data"]["page"]);
    live::report(&format!(
        "après l'écart : {} titres, l'écarté présent : {}",
        after.len(),
        after.contains(&dropped)
    ));
    assert!(!after.contains(&dropped), "le titre écarté ne revient pas");

    // Les nouveautés, vérifiées en différé (ce que le direct a à la place des notifications instantanées).
    let additions = discovery("checkAdditions", json!({ "lang": "fr" }));
    live::report(&format!(
        "discovery/checkAdditions : {} {}",
        live::code(&additions),
        additions["data"].to_string().chars().take(200).collect::<String>()
    ));
    assert_eq!(live::code(&additions), "ok");

    for id in seeds.iter().take(3) {
        let _ = live::ask(
            &json!({ "domain": "library", "type": "setUserData", "toggle": "favorite", "itemId": id, "on": false }),
        );
        let _ = live::ask(
            &json!({ "domain": "library", "type": "setUserData", "toggle": "played", "itemId": id, "on": false }),
        );
    }
}
