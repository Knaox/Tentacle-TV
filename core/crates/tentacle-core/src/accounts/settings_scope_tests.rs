//! La portée AFFICHÉE d'un réglage : là où il vit vraiment, ici et maintenant.

use serde_json::{Value, json};

use super::prefs::{account_pref_document, write_pref_document};
use super::settings_scope::{Backing, ScopeSituation, ShownScope, backing_of, shown_scope};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::session::SessionMode;

fn scopes(host: &TestHost) -> Value {
    let reply = host.ask(json!({ "domain": "accounts", "type": "settingScopes" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn scope(all: &Value, id: &str) -> (Value, Value) {
    (all[id]["scope"].clone(), all[id]["available"].clone())
}

#[test]
fn with_a_server_the_account_settings_follow_the_account() {
    let host = TestHost::with_server_session();
    let all = scopes(&host);
    assert_eq!(scope(&all, "playbackMode"), (json!("account"), json!(true)));
    assert_eq!(scope(&all, "pairedDevices"), (json!("account"), json!(true)));
    assert_eq!(scope(&all, "dataSaver"), (json!("device"), json!(true)));
    assert_eq!(scope(&all, "octaveAppearance"), (json!("octave"), json!(true)));
    // Pas un réglage (un geste, une information) : pas de pastille.
    assert_eq!(scope(&all, "recoReset"), (Value::Null, json!(true)));
    assert_eq!(scope(&all, "recoPersonalized"), (json!("account"), json!(true)));
}

#[test]
fn without_a_server_jellyfin_keeps_them_and_server_only_settings_are_absent() {
    let host = TestHost::with_direct_session();
    let all = scopes(&host);
    assert_eq!(scope(&all, "playbackMode"), (json!("account"), json!(true)));
    assert_eq!(scope(&all, "interfaceLanguage"), (json!("account"), json!(true)));
    assert_eq!(scope(&all, "familyPin"), (json!("account"), json!(true)));
    assert_eq!(scope(&all, "password"), (json!("account"), json!(true)));
    // Seul un serveur les sait : ni ligne, ni pastille.
    assert_eq!(scope(&all, "pairedDevices"), (Value::Null, json!(false)));
    assert_eq!(scope(&all, "trendingNow"), (Value::Null, json!(false)));
    assert_eq!(scope(&all, "recoCommunity"), (Value::Null, json!(false)));
    // Le profil de goût du serveur : rien ne le lit sans lui (D-41 × D-25), même « Réinitialiser ».
    assert_eq!(scope(&all, "recoPersonalized"), (Value::Null, json!(false)));
    assert_eq!(scope(&all, "recoBalance"), (Value::Null, json!(false)));
    assert_eq!(scope(&all, "recoReset"), (Value::Null, json!(false)));
    assert_eq!(scope(&all, "dataSaver"), (json!("device"), json!(true)));
}

#[test]
fn a_document_jellyfin_refused_to_keep_lives_on_this_device() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle?") {
            return None;
        }
        if request.method == HttpMethod::Post {
            return Some(Ok(json_response(403, "")));
        }
        Some(Ok(json_response(200, r#"{"Id":"tentacle","CustomPrefs":{}}"#)))
    });
    let context = host.context();
    let playback = account_pref_document("playback").expect("un document connu");
    host.block_on(write_pref_document(&context, playback, &json!({ "autoSkip": true })))
        .expect("gardé sur l'appareil");
    let all = scopes(&host);
    // Le document de lecture vit sur l'appareil : ses réglages le disent.
    assert_eq!(scope(&all, "playbackMode"), (json!("device"), json!(true)));
    assert_eq!(scope(&all, "upNext"), (json!("device"), json!(true)));
    // Les autres documents vivent toujours chez Jellyfin.
    assert_eq!(scope(&all, "stillWatching"), (json!("account"), json!(true)));
}

#[test]
fn only_the_asked_settings_are_answered() {
    let host = TestHost::with_direct_session();
    let reply = host.ask(json!({ "domain": "accounts", "type": "settingScopes", "ids": ["theme", "inconnu"] }));
    let data = reply["data"].as_object().expect("une table");
    assert_eq!(data.keys().collect::<Vec<_>>(), ["theme"]);
}

#[test]
fn an_unmapped_account_setting_is_never_a_false_account() {
    assert_eq!(backing_of("unReglageNeuf"), Backing::ServerOnly);
    let direct = ScopeSituation {
        mode: Some(SessionMode::Direct),
        server_keeps: false,
    };
    let shown = shown_scope(Some("account"), Backing::ServerOnly, &direct, false);
    assert_eq!((shown.scope, shown.available), (None, false));
    let shown = shown_scope(Some("account"), Backing::Document("reco"), &direct, true);
    assert_eq!(shown.scope, Some(ShownScope::Device));
}

fn entries_of(here: &Value) -> Vec<String> {
    here["view"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|section| section["groups"].as_array().cloned().unwrap_or_default())
        .flat_map(|group| group["entries"].as_array().cloned().unwrap_or_default())
        .filter_map(|entry| entry["id"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn the_settings_here_hide_what_does_not_exist_and_say_where_the_rest_lives() {
    let direct = TestHost::with_direct_session();
    let here = direct.ask(json!({ "domain": "accounts", "type": "settingsHere", "facts": { "desktopApp": true } }));
    assert_eq!(here["status"], "ok", "{here}");
    let ids = entries_of(&here["data"]);
    assert!(ids.contains(&"playbackMode".to_owned()));
    // Sans serveur : ni appareils jumelés, ni tendances.
    assert!(!ids.contains(&"pairedDevices".to_owned()));
    assert!(!ids.contains(&"trendingNow".to_owned()));
    assert_eq!(here["data"]["scopes"]["playbackMode"]["scope"], "account");
    // La Famille existe sans serveur (`family.profiles` : Jellyfin en direct).
    assert!(ids.contains(&"familyProfiles".to_owned()));
    // Le mot de passe se change chez Jellyfin (REC-30) ; supprimer son compte reste au serveur.
    assert!(ids.contains(&"password".to_owned()));
    assert!(!ids.contains(&"deleteAccount".to_owned()));
}

#[test]
fn the_settings_here_name_the_rail_group_of_each_section() {
    let direct = TestHost::with_direct_session();
    let here = direct.ask(json!({ "domain": "accounts", "type": "settingsHere", "facts": { "desktopApp": true } }));
    assert_eq!(here["data"]["railGroups"]["playback"], "watch");
    assert_eq!(here["data"]["railGroups"]["family"], "you");
}

#[test]
fn the_search_here_never_finds_a_setting_absent_from_this_mode() {
    let direct = TestHost::with_direct_session();
    let texts = json!({
        "settingsWeb:entries.pairedDevices.label": "Appareils jumelés",
        "settingsWeb:entries.playbackMode.label": "Ce que fait le lecteur",
    });
    let ask = |query: &str| {
        direct.ask(json!({
            "domain": "accounts", "type": "settingsHereSearch",
            "facts": { "desktopApp": true }, "query": query, "texts": texts,
        }))
    };
    // Sans serveur, « Appareils jumelés » n'existe pas : la recherche ne le trouve pas.
    let absent = ask("jumeles");
    assert_eq!(absent["status"], "ok", "{absent}");
    assert_eq!(absent["data"], json!([]));
    // Un réglage qui existe ici se trouve, sans accents, par préfixe.
    let found = ask("lect");
    let hits = found["data"].as_array().expect("des résultats");
    assert!(hits.iter().any(|hit| hit["entryId"] == "playbackMode"), "{found}");
}

/// Le serveur porte la Famille ; ce compte en a-t-il quelque chose (`familyEntryShown`) ?
fn family_entry_with(overview: &str) -> bool {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"version":"1.50.0"}"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.json(HttpMethod::Get, "/api/family", 200, overview);
    let here = host.ask(json!({ "domain": "accounts", "type": "settingsHere", "facts": { "desktopApp": true } }));
    assert_eq!(here["status"], "ok", "{here}");
    entries_of(&here["data"]).contains(&"familyProfiles".to_owned())
}

#[test]
fn the_family_entry_follows_what_the_account_has_there() {
    // Ni famille, ni invitation, ni geste possible (la Famille coupée) : pas de rubrique (C-16 h).
    let nothing = r#"{"account":{"reviewAccount":false,"personalSession":true},
      "switches":{"families":false,"guests":false},"family":null,"incoming":[]}"#;
    assert!(!family_entry_with(nothing));
    let owner = r#"{"account":{"reviewAccount":false,"personalSession":true},"switches":{"families":true,"guests":true},
      "family":{"role":"owner","owner":{"userId":"u1","name":"Léa"},"profiles":[],
      "rights":{"manageMembers":true,"createGuests":true,"manageGuests":"all"}},"incoming":[]}"#;
    assert!(family_entry_with(owner));
}

#[test]
fn the_old_settings_sections_lead_where_the_reference_sends_them() {
    let paths = crate::accounts::settings_here::settings_legacy_paths();
    assert_eq!(
        paths.get("devices").map(String::as_str),
        Some("/settings/security#pairedDevices")
    );
    assert_eq!(
        paths.get("password").map(String::as_str),
        Some("/settings/security#password")
    );
    assert_eq!(
        paths.get("data").map(String::as_str),
        Some("/settings/playback#dataSaver")
    );
    assert_eq!(paths.get("invites").map(String::as_str), Some("/admin/invites"));
    assert_eq!(
        paths.get("playback"),
        None,
        "une rubrique d'aujourd'hui n'est pas un renvoi"
    );
}
