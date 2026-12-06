//! La photo prise par le moteur, en direct contre l'hôte d'essai : la fiche lue AVEC le compte, la
//! série et la saison, les images, la photo de chaque personne, les planches trickplay, les passages.

use serde_json::json;

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, json_response};
use crate::offline::door_local_tests::kit::{Bench, kept};
use crate::offline::engine::testing::ROOT;

const EPISODE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

fn image(bench: &Bench, path: &str) {
    bench
        .host
        .http
        .answer(HttpMethod::Get, path, Ok(json_response(200, "jpg")));
}

#[test]
fn la_photo_garde_la_fiche_les_personnes_les_planches_et_les_passages() {
    let bench = Bench::direct();
    bench.open(json!({}));
    kept(&bench, EPISODE, b"episode");
    let dto = json!({
        "Id": EPISODE, "Type": "Episode", "Name": "La plante", "SeriesId": "serie", "SeasonId": "saison",
        "RunTimeTicks": 13_000_000_000_i64, "Overview": "Jake…", "Chapters": [],
        "People": [
            { "Id": "andy", "Name": "Andy Samberg", "PrimaryImageTag": "t" },
            { "Id": "sans-photo", "Name": "Quelqu'un" },
        ],
        "MediaSources": [{ "Id": "ms1" }],
        "Trickplay": { "ms1": { "320": {
            "Width": 320, "Height": 180, "TileWidth": 10, "TileHeight": 10, "ThumbnailCount": 150, "Interval": 10_000,
        } } },
    });
    let http = &bench.host.http;
    http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/{EPISODE}"),
        200,
        &dto.to_string(),
    );
    http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/serie"),
        200,
        &json!({ "Id": "serie", "Type": "Series", "People": [{ "Id": "andy", "PrimaryImageTag": "t" }] }).to_string(),
    );
    http.json(
        HttpMethod::Get,
        &format!("/Users/{TEST_USER_ID}/Items/saison"),
        200,
        &json!({ "Id": "saison", "Type": "Season" }).to_string(),
    );
    for path in [
        format!("/Items/{EPISODE}/Images/Primary"),
        "/Items/serie/Images/Backdrop".to_owned(),
        "/Items/serie/Images/Logo".to_owned(),
        "/Items/serie/Images/Primary".to_owned(),
        "/Items/andy/Images/Primary".to_owned(),
        format!("/Videos/{EPISODE}/Trickplay/320/0.jpg"),
        format!("/Videos/{EPISODE}/Trickplay/320/1.jpg"),
    ] {
        image(&bench, &path);
    }
    // En direct, les passages se résolvent dans le cœur depuis Jellyfin.
    http.json(HttpMethod::Get, &format!("/Items/{EPISODE}"), 200, &dto.to_string());
    http.json(
        HttpMethod::Get,
        &format!("/MediaSegments/{EPISODE}"),
        200,
        r#"{"Items":[]}"#,
    );
    http.json(HttpMethod::Get, &format!("/Items/{EPISODE}/Ancestors"), 200, "[]");

    let context = bench.host.context();
    let done = bench
        .host
        .block_on(super::take(&context, EPISODE))
        .expect("la photo se prend");
    for wanted in [
        "item",
        "series",
        "season",
        "primary",
        "backdrop",
        "logo",
        "seriesPrimary",
        "people",
        "trickplay",
        "segments",
    ] {
        assert!(done.contains(&wanted), "{wanted} manque : {done:?}");
    }
    let file = |rel: &str| bench.files.text(&format!("{ROOT}/{rel}"));
    assert!(file(&format!("meta/{EPISODE}/item.json")).is_some_and(|text| text.contains("Andy Samberg")));
    assert!(file("meta/people/andy.jpg").is_some());
    assert!(
        file("meta/people/sans-photo.jpg").is_none(),
        "sans image, rien n'est demandé"
    );
    assert!(file(&format!("meta/{EPISODE}/trickplay/320/1.jpg")).is_some());
    assert!(file(&format!("meta/{EPISODE}/trickplay.json")).is_some_and(|text| text.contains("\"width\":320")));
    assert!(file(&format!("meta/{EPISODE}/segments.json")).is_some_and(|text| text.contains("\"version\":1")));
    // La photo d'une personne ne se demande qu'une fois (partagée entre les titres).
    assert_eq!(http.count(HttpMethod::Get, "/Items/andy/Images/Primary"), 1);
}

#[test]
fn hors_ligne_la_photo_ne_part_pas() {
    let bench = Bench::direct();
    bench.open(json!({}));
    kept(&bench, EPISODE, b"episode");
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    let before = bench.host.http.requests().len();
    let context = bench.host.context();
    assert!(bench.host.block_on(super::take(&context, EPISODE)).is_err());
    assert_eq!(bench.host.http.requests().len(), before);
}

#[test]
fn la_bibliotheque_d_un_titre_garde_est_son_dernier_dossier_de_collection() {
    let ancestors = serde_json::json!([
        { "Id": "saison", "Type": "Season" },
        { "Id": "serie", "Type": "Series" },
        { "Id": "anim", "Type": "CollectionFolder", "Name": "Animés", "CollectionType": "tvshows" },
        { "Id": "racine", "Type": "UserRootFolder" }
    ]);
    let library = super::library::library_of(&ancestors).expect("une bibliothèque");
    assert_eq!(
        (
            library.id.as_str(),
            library.name.as_deref(),
            library.collection_type.as_deref()
        ),
        ("anim", Some("Animés"), Some("tvshows"))
    );
    assert!(super::library::library_of(&serde_json::json!([])).is_none());
}
