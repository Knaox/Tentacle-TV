//! La FICHE en direct, par la porte, contre le Jellyfin du banc : la note personnelle gardée chez
//! Jellyfin (BRIEF § 4 : « NOUVEAU ») et les bandes-annonces de la bibliothèque (défaut `fiche` n° 2).
//! Tout s'écrit sur le Jellyfin JETABLE et se retire à la fin. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

/// Une identité de note qui n'appartient qu'à cet essai (aucun titre réel ne la porte).
const PROBE_TMDB_ID: f64 = 990_014_110.0;

fn ratings() -> Vec<Value> {
    live::ok(&json!({ "domain": "library", "type": "myRatings" }))
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn has_probe(list: &[Value]) -> bool {
    list.iter().any(|entry| entry["tmdbId"] == PROBE_TMDB_ID)
}

#[test]
fn the_fiche_keeps_ratings_and_local_trailers_without_a_tentacle_server() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("fiche", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);

    // La note personnelle : posée, relue par un SECOND relevé, retirée — chez Jellyfin, sans serveur.
    let identity = json!({ "mediaType": "movie", "tmdbId": PROBE_TMDB_ID });
    let rated = live::ask(&json!({ "domain": "library", "type": "rateItem", "identity": identity, "score": 7 }));
    live::report(&format!("rateItem en direct : {}", live::code(&rated)));
    assert_eq!(live::code(&rated), "ok", "la note personnelle se pose en direct");
    assert_eq!(rated["data"]["score"], 7.0);
    assert!(has_probe(&ratings()), "la note posée se relit dans myRatings");
    live::ok(&json!({ "domain": "library", "type": "deleteRating", "identity": identity }));
    assert!(!has_probe(&ratings()), "la note retirée ne revient pas");
    live::report("note personnelle en direct : posée (7), relue, retirée");

    // Les bandes-annonces de la bibliothèque : « Breaking Bad » en porte une au banc.
    let found = http::request(
        "GET",
        &format!(
            "{}/Users/{}/Items?Recursive=true&IncludeItemTypes=Series&SearchTerm=Breaking%20Bad&Fields=LocalTrailerCount,SpecialFeatureCount",
            banc.jellyfin, banc.user_id
        ),
        Some(&banc.token),
        None,
    );
    let owner = found.json()["Items"][0].clone();
    assert!(
        owner["LocalTrailerCount"].as_f64().unwrap_or(0.0) >= 1.0,
        "le banc a changé : « Breaking Bad » n'a plus de bande-annonce locale"
    );
    let extras = live::ask(&json!({ "domain": "library", "type": "localExtras", "owners": [owner] }));
    live::report(&format!(
        "localExtras : {} — {} extra(s), {} bande(s)-annonce(s)",
        live::code(&extras),
        extras["data"]["local"].as_array().map_or(0, Vec::len),
        extras["data"]["trailerIds"].as_array().map_or(0, Vec::len)
    ));
    assert_eq!(live::code(&extras), "ok", "les extras locaux se lisent en direct");
    assert!(
        extras["data"]["trailerIds"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty()),
        "aucune bande-annonce locale rendue pour un titre qui en a une : {}",
        extras["data"]
    );
}
