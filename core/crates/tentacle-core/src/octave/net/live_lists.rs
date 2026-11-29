//! L'ORDRE des listes et les RUBRIQUES de la bibliothèque en direct, éprouvés
//! contre un VRAI Jellyfin : le tri d'une liste écrit dans les préférences du
//! compte chez Jellyfin puis relu, un album mis en favori qui paraît dans sa
//! rubrique, l'ordre d'une rubrique gardé. Sur le Jellyfin JETABLE du banc de
//! la refonte seulement (il écrit) :
//!
//!   . ~/.cache/tentacle-test/refonte/banc/env.sh Knaoxtest
//!   OCTAVE_LIVE_BASE=$BANC_JF_URL OCTAVE_LIVE_TOKEN=$BANC_JF_TOKEN OCTAVE_LIVE_USER=$BANC_JF_USER_ID \
//!     cargo test -p tentacle-core octave::net::live_lists -- --ignored --nocapture

use serde_json::json;

use super::live_covers::host_on_the_bench;
use super::tests::music;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} manque : voir l'en-tête de ce fichier"))
}

#[test]
#[ignore = "banc : écrit sur le Jellyfin jetable de la refonte (voir l'en-tête du fichier)"]
fn in_direct_mode_the_order_and_the_shelves_live_in_the_account_at_jellyfin() {
    let (base, token, user) = (
        env("OCTAVE_LIVE_BASE"),
        env("OCTAVE_LIVE_TOKEN"),
        env("OCTAVE_LIVE_USER"),
    );
    assert!(
        base.starts_with("http://127.0.0.1:"),
        "l'essai n'écrit que sur un Jellyfin LOCAL jetable"
    );
    let host = host_on_the_bench(&base, &token, &user);

    // Le tri des likés : écrit chez Jellyfin, relu par un AUTRE cœur (un autre appareil du compte).
    let prefs =
        json!({ "sort": "title", "direction": "asc", "custom": [{ "k": "jf:banc-un" }, { "k": "jf:banc-deux" }] });
    let saved = music(
        &host,
        json!({ "call": "saveListPrefs", "key": "liked", "prefs": prefs }),
    );
    assert_eq!(saved["data"], prefs, "{saved}");
    let other_device = host_on_the_bench(&base, &token, &user);
    let read = music(&other_device, json!({ "call": "listPrefs", "key": "liked" }));
    assert_eq!(
        read["data"], prefs,
        "la préférence suit le compte d'un appareil à l'autre"
    );

    // Un album en favori : il paraît dans sa rubrique ; l'ordre de la rubrique est gardé.
    let albums = music(&host, json!({ "call": "albums", "limit": 50 }));
    let album = albums["data"]["items"][0]["jellyfinId"]
        .as_str()
        .expect("un album")
        .to_owned();
    let done = music(
        &host,
        json!({ "call": "shelfFavorite", "request": { "section": "albums", "jellyfinId": album, "favorite": true } }),
    );
    assert_eq!(done["data"]["favorite"], true, "{done}");
    let key = format!("jf:{album}");
    music(
        &host,
        json!({ "call": "shelfOrder", "section": "albums", "keys": [key] }),
    );
    let shelves = music(&other_device, json!({ "call": "shelves" }));
    let listed: Vec<&str> = shelves["data"]["albums"]
        .as_array()
        .expect("la rubrique des albums")
        .iter()
        .filter_map(|album| album["key"].as_str())
        .collect();
    assert!(
        listed.contains(&key.as_str()),
        "l'album favori paraît dans sa rubrique : {listed:?}"
    );
    assert_eq!(shelves["data"]["order"]["albums"], json!([key]));
    // Une rubrique d'artistes se lit aussi (`/Artists`, favoris du compte).
    assert!(shelves["data"]["artists"].is_array(), "{shelves}");

    // Le banc retrouve son état : plus de favori, le tri par défaut.
    music(
        &host,
        json!({ "call": "shelfFavorite", "request": { "section": "albums", "jellyfinId": album, "favorite": false } }),
    );
    let default = json!({ "sort": "added", "direction": "desc", "custom": null });
    music(
        &host,
        json!({ "call": "saveListPrefs", "key": "liked", "prefs": default }),
    );
    println!("ordre et rubriques : écrits chez Jellyfin, relus par un autre cœur");
}
