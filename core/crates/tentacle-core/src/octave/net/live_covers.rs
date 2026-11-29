//! Les POCHETTES d'Octave en direct, éprouvées contre un VRAI Jellyfin — le
//! bug vu par Damien le 13/11 : le mobile connecté directement à Jellyfin
//! montrait les noms des albums, pas leurs images. Le cœur rendait un CHEMIN
//! (`/Items/<id>/Images/Primary`) que le client résolvait contre un serveur
//! Tentacle absent en direct.
//!
//! L'essai joue la bibliothèque par la porte (albums, un album et ses titres,
//! artistes, accueil, recherche) sur le Jellyfin JETABLE du banc de la refonte
//! (`refonte/BANC.md` : cinq albums, quatre illustrés de quatre façons, un
//! témoin sans image), puis OUVRE chaque pochette rendue, telle quelle et sans
//! jeton : elle doit répondre une image.
//!
//!   . ~/.cache/tentacle-test/refonte/banc/env.sh Knaoxtest
//!   OCTAVE_LIVE_BASE=$BANC_JF_URL OCTAVE_LIVE_TOKEN=$BANC_JF_TOKEN OCTAVE_LIVE_USER=$BANC_JF_USER_ID \
//!     cargo test -p tentacle-core octave::net::live_covers -- --ignored --nocapture
//!
//! Le jeton ne part que dans l'en-tête des requêtes du cœur ; aucune adresse ni
//! aucun identifiant du banc ne s'écrit dans le dépôt. `host_on_the_bench` sert
//! aussi l'essai de l'ordre et des rubriques (`live_lists.rs`).

use std::process::Command;

use serde_json::{Value, json};

use super::tests::music;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_USER_ID, TestHost, json_response};

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} manque : voir l'en-tête de ce fichier"))
}

/// Un cœur en session directe dont chaque requête part au vrai Jellyfin du banc.
pub(super) fn host_on_the_bench(base: &str, token: &str, user: &str) -> TestHost {
    let host = TestHost::with_direct_session();
    let (base, token, user) = (base.to_owned(), token.to_owned(), user.to_owned());
    host.http.handle(move |request| {
        let url = request.url.replace(TEST_JELLYFIN_URL, &base).replace(TEST_USER_ID, &user);
        let method = format!("{:?}", request.method).to_uppercase();
        let auth = format!(
            r#"Authorization: MediaBrowser Client="banc-octave", Device="banc", DeviceId="banc-octave-refonte", Version="0.0.0", Token="{token}""#
        );
        let mut curl = Command::new("curl");
        curl.args(["-s", "-m", "60", "-w", "\n%{http_code}", "-X", &method, &url, "-H", &auth])
            .args(["-H", "Accept: application/json"]);
        // Une écriture (préférences du compte, favori) part avec son corps, au nom du compte du banc.
        if let Some(sent) = request.body.as_deref() {
            let sent = String::from_utf8_lossy(sent).replace(TEST_USER_ID, &user);
            curl.args(["-H", "Content-Type: application/json", "--data-binary", &sent]);
        }
        let output = curl.output().expect("curl");
        let raw = String::from_utf8_lossy(&output.stdout).into_owned();
        let (body, status) = raw.rsplit_once('\n').expect("statut");
        let status: u16 = status.trim().parse().expect("statut");
        Some(Ok(json_response(status, &body.replace(&user, TEST_USER_ID))))
    });
    host
}

/// Ouvre une adresse SANS aucun en-tête d'authentification : (statut, type).
fn open_without_token(url: &str) -> (u16, String) {
    let output = Command::new("curl")
        .args([
            "-s",
            "-o",
            "/dev/null",
            "-m",
            "30",
            "-w",
            "%{http_code} %{content_type}",
            url,
        ])
        .output()
        .expect("curl");
    let raw = String::from_utf8_lossy(&output.stdout).into_owned();
    let (status, kind) = raw.split_once(' ').unwrap_or((&raw, ""));
    (status.parse().unwrap_or(0), kind.to_owned())
}

/// La pochette rendue par le cœur doit être une adresse ABSOLUE de ce
/// Jellyfin, qui répond une image sans jeton.
fn assert_displayable(cover: &Value, what: &str, base: &str) {
    let url = cover
        .as_str()
        .unwrap_or_else(|| panic!("{what} : pas de pochette ({cover})"));
    assert!(
        url.starts_with(TEST_JELLYFIN_URL),
        "{what} : la pochette doit être une adresse absolue de Jellyfin — le client n'a pas d'autre hôte ({url})"
    );
    let real = url.replacen(TEST_JELLYFIN_URL, base, 1);
    let (status, kind) = open_without_token(&real);
    assert_eq!(status, 200, "{what} : la pochette ne s'ouvre pas sans jeton");
    assert!(kind.starts_with("image/"), "{what} : ce n'est pas une image ({kind})");
}

#[test]
#[ignore = "banc : demande le Jellyfin jetable de la refonte (voir l'en-tête du fichier)"]
fn in_direct_mode_every_illustrated_album_shows_its_cover() {
    let (base, token, user) = (
        env("OCTAVE_LIVE_BASE"),
        env("OCTAVE_LIVE_TOKEN"),
        env("OCTAVE_LIVE_USER"),
    );
    assert!(
        base.starts_with("http://127.0.0.1:"),
        "l'essai ne parle qu'à un Jellyfin LOCAL jetable"
    );
    let host = host_on_the_bench(&base, &token, &user);

    let page = music(&host, json!({ "call": "albums", "limit": 50 }));
    let albums = page["data"]["items"].as_array().expect("des albums").clone();
    let illustrated: Vec<&Value> = albums.iter().filter(|album| album["title"] != "Sans Image").collect();
    assert!(illustrated.len() >= 4, "le banc a quatre albums illustrés : {albums:?}");
    for album in &illustrated {
        assert_displayable(&album["artworkUrl"], &format!("album « {} »", album["title"]), &base);
    }
    let witness = albums.iter().find(|album| album["title"] == "Sans Image");
    if let Some(witness) = witness {
        assert_eq!(witness["artworkUrl"], Value::Null, "le témoin n'a pas d'image");
    }

    // Les titres d'un album prennent sa pochette (la leur, ou celle de l'album).
    for album in &illustrated {
        let detail = music(&host, json!({ "call": "album", "id": album["jellyfinId"] }));
        for track in detail["data"]["tracks"].as_array().expect("des titres") {
            assert_displayable(&track["artworkUrl"], &format!("titre « {} »", track["title"]), &base);
        }
    }

    // L'accueil et la recherche rendent la même forme.
    let home = music(&host, json!({ "call": "home" }));
    for album in home["data"]["recentlyAdded"].as_array().into_iter().flatten() {
        if album["title"] != "Sans Image" {
            assert_displayable(&album["artworkUrl"], &format!("accueil « {} »", album["title"]), &base);
        }
    }
    let found = music(&host, json!({ "call": "search", "q": "Album", "limit": 20 }));
    let found_albums = found["data"]["albums"].as_array().expect("la recherche").clone();
    assert!(
        !found_albums.is_empty(),
        "la recherche « Album » trouve les albums du banc"
    );
    for album in &found_albums {
        assert_displayable(
            &album["artworkUrl"],
            &format!("recherche « {} »", album["title"]),
            &base,
        );
    }
    println!(
        "pochettes ouvertes : {} albums, leurs titres, l'accueil, {} résultats de recherche",
        illustrated.len(),
        found_albums.len()
    );
}
