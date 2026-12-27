//! Le « Jellyfin local » : les DTO servis depuis la photo, et PAR LA PORTE, qu'un titre gardé se lit
//! hors ligne sans qu'AUCUNE requête n'arrive à l'hôte (I-11) ni n'attende (I-13).

use serde_json::{Value, json};

use super::index::Kept;
use super::items::Local;
use super::{answer, images};
use crate::host::HttpMethod;
use crate::offline::door_local_tests::kit::{Bench, kept};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::testing::{ROOT, memory_volume};

fn episode(id: &str, season: (&str, i64), index: i64, position: i64, played: bool) -> Kept {
    Kept {
        item_id: id.to_owned(),
        kind: "episode".to_owned(),
        series_id: Some("serie".to_owned()),
        season_id: Some(season.0.to_owned()),
        series_name: Some("Brooklyn".to_owned()),
        index_number: Some(index),
        parent_index_number: Some(season.1),
        runtime_ticks: Some(13_000_000_000),
        position_ticks: position,
        played,
        updated_at: (position > 0 || played).then_some(1_700_000_000_000),
        ..Kept::default()
    }
}

fn local() -> Local {
    let (files, volume) = memory_volume();
    let write = |rel: &str, body: Value| {
        files
            .write_bytes(&format!("{ROOT}/{rel}"), body.to_string().as_bytes())
            .expect("le disque en mémoire écrit");
    };
    write(
        "meta/e2/item.json",
        json!({
            "Id": "e2", "Type": "Episode", "Name": "La plante", "Overview": "Jake…", "SeriesId": "serie",
            "SeasonId": "s1", "IndexNumber": 2, "ParentIndexNumber": 1, "RunTimeTicks": 13_000_000_000_i64,
            "People": [{ "Id": "andy", "Name": "Andy Samberg", "Role": "Jake", "PrimaryImageTag": "t" }],
            "UserData": { "IsFavorite": true, "PlaybackPositionTicks": 999, "Played": true },
        }),
    );
    write(
        "meta/e2/series.json",
        json!({ "Id": "serie", "Type": "Series", "Name": "Brooklyn Nine-Nine", "Genres": ["Comédie"] }),
    );
    write(
        "meta/e2/season.json",
        json!({ "Id": "s1", "Type": "Season", "Name": "Saison 1", "IndexNumber": 1 }),
    );
    files
        .write_bytes(&format!("{ROOT}/meta/e2/backdrop.jpg"), b"jpg")
        .expect("écrit");
    files
        .write_bytes(&format!("{ROOT}/meta/people/andy.jpg"), b"jpg")
        .expect("écrit");
    Local {
        volume,
        kept: vec![
            episode("e3", ("s1", 1), 3, 0, false),
            episode("e1", ("s1", 1), 1, 0, true),
            episode("e2", ("s1", 1), 2, 4_000_000_000, false),
            episode("e9", ("s2", 2), 1, 0, false),
        ],
    }
}

fn get(local: &Local, path: &str, query: &[(&str, &str)]) -> Option<Value> {
    let query: Vec<(String, String)> = query
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    answer(local, path, &query)
}

#[test]
fn un_titre_garde_rend_sa_photo_avec_la_progression_de_l_appareil() {
    let local = local();
    let dto = get(&local, "/Users/u/Items/e2", &[("Fields", "Overview")]).expect("servi");
    assert_eq!(dto["Overview"], "Jake…");
    assert_eq!(dto["People"][0]["Name"], "Andy Samberg");
    // La progression figée dans la photo cède à celle de l'appareil ; le favori reste.
    assert_eq!(dto["UserData"]["PlaybackPositionTicks"], 4_000_000_000_i64);
    assert_eq!(dto["UserData"]["Played"], false);
    assert_eq!(dto["UserData"]["IsFavorite"], true);
    assert!(dto["UserData"]["LastPlayedDate"].is_string());
    // Sans photo : ce que la base en sait, jamais un refus.
    let bare = get(&local, "/Items/e3", &[]).expect("servi");
    assert_eq!(bare["Type"], "Episode");
    assert_eq!(bare["IndexNumber"], 3);
}

#[test]
fn la_serie_et_ses_saisons_sont_celles_des_episodes_gardes() {
    let local = local();
    let series = get(&local, "/Users/u/Items/serie", &[]).expect("servie");
    assert_eq!(series["Name"], "Brooklyn Nine-Nine");
    assert_eq!(series["ChildCount"], 2);
    assert_eq!(series["UserData"]["UnplayedItemCount"], 3);
    let seasons = get(&local, "/Shows/serie/Seasons", &[("userId", "u")]).expect("servies");
    let names: Vec<&str> = seasons["Items"]
        .as_array()
        .expect("une page")
        .iter()
        .filter_map(|season| season["Id"].as_str())
        .collect();
    assert_eq!(names, ["s1", "s2"]);
    assert_eq!(seasons["Items"][1]["Name"], "Saison 2");
    let episodes = get(&local, "/Shows/serie/Episodes", &[("SeasonId", "s1")]).expect("servis");
    let order: Vec<&str> = episodes["Items"]
        .as_array()
        .expect("une page")
        .iter()
        .filter_map(|episode| episode["Id"].as_str())
        .collect();
    assert_eq!(order, ["e1", "e2", "e3"]);
}

#[test]
fn une_personne_et_sa_filmographie_sont_les_titres_gardes_ou_elle_figure() {
    let local = local();
    let person = get(&local, "/Users/u/Items/andy", &[]).expect("servie");
    assert_eq!(person["Name"], "Andy Samberg");
    let film = get(&local, "/Users/u/Items", &[("PersonIds", "andy")]).expect("servie");
    assert_eq!(film["TotalRecordCount"], 1);
    let ids = get(&local, "/Users/u/Items", &[("Ids", "e1,inconnu")]).expect("servie");
    assert_eq!(ids["TotalRecordCount"], 1);
}

#[test]
fn ce_qui_n_est_pas_garde_n_a_pas_de_reponse() {
    let local = local();
    assert!(get(&local, "/Users/u/Items/inconnu", &[]).is_none());
    assert!(get(&local, "/Users/u/Items/Resume", &[]).is_none());
    assert!(get(&local, "/Shows/NextUp", &[]).is_none());
    assert!(get(&local, "/Users/u/Items", &[("ParentId", "x")]).is_none());
}

#[test]
fn les_images_gardees_ont_une_adresse_locale_les_autres_aucune() {
    let local = local();
    let backdrop = images::image_file(&local, "serie", "Backdrop").expect("le décor de la série");
    assert_eq!(backdrop, format!("{ROOT}/meta/e2/backdrop.jpg"));
    assert!(images::image_file(&local, "andy", "Primary").is_some());
    assert_eq!(images::image_file(&local, "e1", "Primary"), None);
    assert_eq!(images::image_path_parts("/Items/x/Images/Logo"), Some(("x", "Logo")));
    assert_eq!(images::file_url("/a b/c#d.jpg"), "file:///a%20b/c%23d.jpg");
    // Le dossier d'un téléphone est déjà une adresse.
    let phone = "file:///data/user/0/app/files/offline/meta/e1/primary.jpg";
    assert_eq!(images::file_url(phone), phone);
}

const FILM: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Un film gardé, sa photo posée, puis le mode hors ligne MANUEL.
fn kept_then_manual() -> Bench {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, FILM, b"film");
    let item = json!({
        "Id": FILM, "Type": "Movie", "Name": "Le film", "Overview": "Un résumé.", "RunTimeTicks": 60_000_000_000_i64,
        "Genres": ["Drame"], "ProductionYear": 2024, "Chapters": [],
        "MediaSources": [{ "Id": "ms1", "MediaStreams": [] }],
    });
    bench
        .files
        .write_bytes(&format!("{ROOT}/meta/{FILM}/item.json"), item.to_string().as_bytes())
        .expect("écrit");
    let manual = bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": true }));
    assert_eq!(manual["status"], "ok", "{manual}");
    bench
}

#[test]
fn hors_ligne_manuel_un_titre_garde_se_lit_sans_qu_aucune_requete_ne_parte() {
    let bench = kept_then_manual();
    let before = bench.host.http.requests().len();
    let started = bench.host.elapsed_ms();

    let source = bench.ask("localSource", json!({ "itemId": FILM }));
    assert_eq!(source["title"], FILM, "{source}");
    let ask = |intent: Value| {
        let reply = bench.host.ask(intent.clone());
        assert_eq!(reply["status"], "ok", "{intent} : {reply}");
        reply["data"].clone()
    };
    let fiche = ask(json!({ "domain": "library", "type": "ficheView", "itemId": FILM }));
    assert_eq!(fiche["overview"], "Un résumé.");
    assert_eq!(fiche["genres"], json!(["Drame"]));
    let watch = ask(json!({ "domain": "playback", "type": "watchItem", "itemId": FILM }));
    assert_eq!(watch["title"], "Le film");
    ask(json!({ "domain": "playback", "type": "loadSegments", "itemId": FILM }));
    bench.ask(
        "savePlaybackState",
        json!({ "itemId": FILM, "positionTicks": 10_000_000_i64, "played": false, "queueForSync": true }),
    );
    // Ce qui n'a pas de réponse locale est refusé, sans partir.
    let resume = bench.host.ask(json!({ "domain": "library", "type": "homeResume" }));
    assert_eq!(resume["status"], "refused", "{resume}");
    bench.host.settle();

    assert_eq!(bench.host.http.requests().len(), before, "{:?}", bench.host.http.urls());
    assert_eq!(bench.host.elapsed_ms(), started, "rien n'a attendu une horloge");
    let context = bench.host.context();
    assert!(context.net.is_silenced());
    // Sortir du mode manuel lève le silence.
    bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": false }));
    assert!(!context.net.is_silenced());
}

#[test]
fn hors_ligne_le_logo_de_la_seance_est_celui_que_l_appareil_garde() {
    let bench = kept_then_manual();
    let watch = |bench: &Bench| {
        let reply = bench
            .host
            .ask(json!({ "domain": "playback", "type": "watchItem", "itemId": FILM }));
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    };
    assert!(
        watch(&bench)["logoUrl"].is_null(),
        "sans logo gardé : le titre s'écrit (L-4)"
    );
    bench
        .files
        .write_bytes(&format!("{ROOT}/meta/{FILM}/logo.png"), b"png")
        .expect("écrit");
    let url = watch(&bench)["logoUrl"].as_str().unwrap_or_default().to_owned();
    assert!(
        url.starts_with("file://") && url.ends_with(&format!("/meta/{FILM}/logo.png")),
        "le logo gardé, jamais une adresse du serveur : {url}"
    );
}

#[test]
fn en_mode_manuel_le_transport_lui_meme_se_tait() {
    let bench = kept_then_manual();
    let context = bench.host.context();
    let request = crate::host::HttpRequest::new(HttpMethod::Get, "https://tentacle.test/api/health");
    let sent = bench.host.block_on(context.host.http.send(request));
    assert!(sent.is_err());
    assert!(context.net.held_count() >= 1);
    assert!(
        bench
            .host
            .http
            .requests()
            .iter()
            .all(|request| !request.url.ends_with("/api/health"))
    );
}
