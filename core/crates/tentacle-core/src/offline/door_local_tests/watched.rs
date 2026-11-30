//! « Marquer comme vu / non vu » HORS LIGNE (J-5 de la vague 4J), par la porte : le MÊME geste
//! qu'en ligne (`library.setUserData`), servi par le « Jellyfin local » — état tenu par l'appareil,
//! AUCUNE requête tant que le moteur est hors ligne (I-11), puis le geste rejoué au retour : un
//! titre, un « non vu » (qui survit à une reprise partielle), une saison entière — sauf les
//! épisodes que le serveur a vus après (dernier écrivain gagne, épisode par épisode).

use serde_json::{Value, json};

use super::kit::{Bench, save};
use super::sync::{Calls, modes, sync, told};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, json_response, path_and_query};
use crate::offline::door_engine_tests::kit::transfer;
use crate::offline::rules::js_date::js_date_to_iso_string;

const SERIES: &str = "serie";
const SEASON: &str = "s1";

/// Un épisode gardé jusqu'au bout (Original de quatre octets).
fn kept_episode(bench: &Bench, item_id: &str, index: i64) {
    let file = bench.keep(json!({
        "itemId": item_id, "mediaSourceId": "ms1", "variant": "original", "containerExt": "mkv",
        "expectedSize": 4, "kind": "episode", "seriesId": SERIES, "seasonId": SEASON, "title": item_id,
        "seriesName": "La série", "indexNumber": index, "parentIndexNumber": 1, "autoDeleteAfterWatch": false,
    }));
    let (_, request) = transfer(&bench.events());
    bench.deliver(file, &request, b"epis");
}

fn manual(bench: &Bench, on: bool) {
    let reply = bench
        .host
        .ask(json!({ "domain": "connectivity", "type": "setManual", "on": on }));
    assert_eq!(reply["status"], "ok", "{reply}");
}

/// Le serveur répond de nouveau (la sonde du retour le constate), puis le mode manuel s'éteint.
fn back_online(bench: &Bench) {
    bench.host.http.handle(|request| {
        let path = path_and_query(&request.url);
        if path == "/api/health" {
            return Some(Ok(json_response(200, r#"{"status":"ok"}"#)));
        }
        path.ends_with("/System/Info/Public")
            .then(|| Ok(json_response(200, r#"{"Id":"jf"}"#)))
    });
    manual(bench, false);
    bench.host.settle();
}

/// Le geste d'en ligne, tel que la fiche le pose ; rend la réponse entière.
fn gesture(bench: &Bench, toggle: &str, item_id: &str, on: bool) -> Value {
    bench.host.ask(json!({
        "domain": "library", "type": "setUserData", "toggle": toggle, "itemId": item_id, "on": on,
    }))
}

fn pending(bench: &Bench) -> Value {
    bench.ask("pendingReports", json!({}))
}

/// « Vu » sur l'appareil, lu dans la liste du moteur — sans la relecture du serveur que fait
/// `localSource` en ligne (le faux serveur, lui, reste figé avant l'envoi).
fn played(bench: &Bench, item_id: &str) -> bool {
    let list = bench.ask("list", json!({}));
    let entry = list
        .as_array()
        .and_then(|entries| entries.iter().find(|entry| entry["itemId"] == item_id))
        .cloned()
        .unwrap_or_else(|| panic!("{item_id} gardé : {list}"));
    entry["played"] == true
}

fn iso(ms: i64) -> String {
    js_date_to_iso_string(ms as f64).expect("une date")
}

/// L'état serveur de titres : `(id, vu, date)` ; un dossier se dit `IsFolder`.
fn items(entries: &[(&str, bool, Option<i64>)], folder: Option<&str>) -> String {
    let items: Vec<Value> = entries
        .iter()
        .map(|(id, played, date)| {
            let mut data = json!({ "Played": played, "PlaybackPositionTicks": 0 });
            if let Some(date) = date {
                data["LastPlayedDate"] = json!(iso(*date));
            }
            json!({ "Id": id, "IsFolder": Some(*id) == folder, "UserData": data })
        })
        .collect();
    json!({ "Items": items }).to_string()
}

/// La lecture groupée (`ids=`) et celle des épisodes d'un dossier (`ParentId=`), séparées.
fn serve_items(bench: &Bench, prefix: &str, batch: String, children: String) {
    let path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
    bench.host.http.json(HttpMethod::Get, &path, 200, &batch);
    bench.host.http.handle(move |request| {
        (request.method == HttpMethod::Get && request.url.contains("ParentId="))
            .then(|| Ok(json_response(200, &children)))
    });
}

#[test]
fn un_episode_garde_se_marque_vu_puis_non_vu_hors_ligne_sans_requete_et_le_serveur_l_apprend_au_retour() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept_episode(&bench, "e1", 1);
        manual(&bench, true);
        bench.host.settle();
        let before = bench.host.http.requests().len();

        let reply = gesture(&bench, "played", "e1", true);
        assert_eq!(reply["status"], "ok", "{reply}");
        assert_eq!(reply["data"]["userData"]["Played"], true);
        assert!(played(&bench, "e1"));
        let reply = gesture(&bench, "played", "e1", false);
        assert_eq!(reply["status"], "ok", "{reply}");
        assert!(!played(&bench, "e1"));
        let queued = pending(&bench);
        assert_eq!(
            (&queued[0]["itemId"], &queued[0]["unplayed"], &queued[0]["played"]),
            (&json!("e1"), &json!(true), &json!(false))
        );
        // Ce qui exige le serveur reste refusé ; un titre non gardé aussi.
        assert_eq!(gesture(&bench, "favorite", "e1", true)["status"], "refused");
        assert_eq!(gesture(&bench, "played", "inconnu", true)["status"], "refused");
        bench.host.settle();
        assert_eq!(bench.host.http.requests().len(), before, "{:?}", bench.host.http.urls());

        // Retour en ligne : le serveur le disait vu avant le geste ; il le dé-marque.
        back_online(&bench);
        let gesture_at = queued[0]["occurredAtUtc"].as_i64().expect("une date");
        serve_items(
            &bench,
            prefix,
            items(&[("e1", true, Some(gesture_at - 86_400_000))], None),
            "{}".into(),
        );
        let unplay = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/e1");
        bench.host.http.json(HttpMethod::Delete, &unplay, 200, "{}");
        let mut calls = Calls::start(&bench);
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        assert_eq!(told(&calls.take(&bench))[1], (HttpMethod::Delete, unplay));
        assert_eq!(pending(&bench), json!([]));
        assert!(!played(&bench, "e1"));
    }
}

#[test]
fn un_non_vu_repris_en_partie_hors_ligne_part_avec_sa_position_et_played_faux() {
    let (bench, prefix) = (Bench::direct(), "");
    bench.open(json!({}));
    kept_episode(&bench, "e1", 1);
    manual(&bench, true);
    assert_eq!(gesture(&bench, "played", "e1", false)["status"], "ok");
    save(&bench, "e1", 5_000_000_000, false);
    back_online(&bench);
    serve_items(&bench, prefix, items(&[("e1", true, Some(1))], None), "{}".into());
    let path = format!("{prefix}/UserItems/e1/UserData");
    bench.host.http.json(HttpMethod::Post, &path, 200, "{}");
    let mut calls = Calls::start(&bench);
    assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
    let requests = calls.take(&bench);
    assert_eq!(told(&requests)[1], (HttpMethod::Post, path));
    let body: Value = serde_json::from_slice(requests[1].body.as_deref().expect("un corps")).expect("du JSON");
    assert_eq!(body["Played"], false);
    assert_eq!(body["PlaybackPositionTicks"], 5_000_000_000_i64);
}

#[test]
fn saison_vue_hors_ligne_marque_les_episodes_gardes_et_rejoue_le_geste_entier_au_retour() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept_episode(&bench, "e1", 1);
        kept_episode(&bench, "e2", 2);
        manual(&bench, true);
        assert_eq!(gesture(&bench, "played", SEASON, true)["status"], "ok");
        assert!(played(&bench, "e1") && played(&bench, "e2"));
        let queued = pending(&bench);
        assert_eq!(queued.as_array().map(Vec::len), Some(1), "{queued}");
        assert_eq!(queued[0]["itemId"], SEASON);

        // Au retour : personne n'a rien vu depuis — UNE requête, le geste d'en ligne.
        back_online(&bench);
        let batch = items(
            &[(SEASON, false, None), ("e1", false, None), ("e2", false, None)],
            Some(SEASON),
        );
        let children = items(&[("e1", false, None), ("e2", false, None), ("e3", false, None)], None);
        serve_items(&bench, prefix, batch, children);
        let mark = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/{SEASON}");
        bench.host.http.json(HttpMethod::Post, &mark, 200, "{}");
        bench.host.advance(120_000);
        assert_eq!(sync(&bench, "all")["pushed"], 1);
        assert_eq!(bench.host.http.count(HttpMethod::Post, &mark), 1);
        // La lecture d'avant l'envoi (« non vu ») ne dé-marque pas ce que le geste vient de dire.
        assert!(played(&bench, "e1") && played(&bench, "e2"));
        assert_eq!(pending(&bench), json!([]));
    }
}

#[test]
fn saison_non_vue_hors_ligne_epargne_l_episode_que_le_serveur_a_vu_apres() {
    let (bench, prefix) = (Bench::server(), "/api/jellyfin");
    bench.open(json!({}));
    kept_episode(&bench, "e1", 1);
    kept_episode(&bench, "e2", 2);
    manual(&bench, true);
    assert_eq!(gesture(&bench, "played", SEASON, false)["status"], "ok");
    let at = pending(&bench)[0]["occurredAtUtc"].as_i64().expect("une date");
    assert!(!played(&bench, "e1") && !played(&bench, "e2"));

    back_online(&bench);
    // e1 : vu ailleurs UNE HEURE APRÈS le geste ; e2 : vu la veille.
    let later = Some(at + 3_600_000);
    let before = Some(at - 86_400_000);
    let batch = items(
        &[(SEASON, true, None), ("e1", true, later), ("e2", true, before)],
        Some(SEASON),
    );
    let children = items(&[("e1", true, later), ("e2", true, before)], None);
    serve_items(&bench, prefix, batch, children);
    let unplay_e2 = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/e2");
    bench.host.http.json(HttpMethod::Delete, &unplay_e2, 200, "{}");
    bench.host.advance(120_000);
    sync(&bench, "all");
    // Épisode par épisode : e2 seul est dé-marqué, jamais la saison entière.
    let deletes: Vec<String> = told(&bench.host.http.requests())
        .into_iter()
        .filter(|(method, _)| *method == HttpMethod::Delete)
        .map(|(_, path)| path)
        .collect();
    assert_eq!(deletes, [unplay_e2]);
    // Le serveur, plus récent pour e1, l'emporte sur l'appareil.
    assert!(played(&bench, "e1"));
    assert!(!played(&bench, "e2"));
}
