//! « LECTURE » D'UNE SÉRIE en direct, par la porte, contre le banc : le moteur désigne l'épisode
//! que la pilule de la fiche lance (`seriesWatch`) — en session directe ET par le serveur de banc
//! (défaut L-2 de la recette, vague 2 : la fiche de « Breaking Bad » n'avait pas de « Lecture »).
//! Lecture seule. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn series_id(banc: &live::Banc) -> String {
    let found = http::request(
        "GET",
        &format!(
            "{}/Users/{}/Items?Recursive=true&IncludeItemTypes=Series&SearchTerm=Breaking%20Bad",
            banc.jellyfin, banc.user_id
        ),
        Some(&banc.token),
        None,
    );
    found.json()["Items"][0]["Id"].as_str().unwrap_or_default().to_owned()
}

fn series_watch(series_id: &str) -> Value {
    live::ask(&json!({ "domain": "library", "type": "seriesWatch", "seriesId": series_id }))
}

#[test]
fn a_series_fiche_always_has_its_episode_to_play() {
    let Some(banc) = live::banc() else { return };
    let series = series_id(&banc);
    assert!(
        !series.is_empty(),
        "le banc a changé : « Breaking Bad » est introuvable"
    );

    let _engine = live::Engine::start("series-play", "desktop");
    live::login_direct(&banc, &banc.user, &banc.password);
    let reply = series_watch(&series);
    live::report(&format!(
        "seriesWatch en direct : {} — {}",
        live::code(&reply),
        reply["data"]["target"]
    ));
    assert_eq!(live::code(&reply), "ok");
    assert_eq!(
        reply["data"]["target"]["kind"], "episode",
        "une série pas commencée lance son premier épisode"
    );

    live::login_server(&banc, &banc.user, &banc.password);
    let reply = series_watch(&series);
    live::report(&format!(
        "seriesWatch par le serveur : {} — {}",
        live::code(&reply),
        reply["data"]["target"]
    ));
    assert_eq!(live::code(&reply), "ok");
    assert_eq!(reply["data"]["target"]["kind"], "episode");
}
