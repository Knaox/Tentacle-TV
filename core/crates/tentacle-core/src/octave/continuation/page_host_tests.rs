//! La rubrique de la page d'une playlist DE BOUT EN BOUT, par la porte (S1205) : la demande de la page, le lot
//! adopté par la file, le passage playlist → suggestions, cinq puis cinq autres, et ce qui la fait taire.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::host_tests::{launch, queue, sent_to, track};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response};

/// Un serveur dont la n-ième demande de suggestions rend les titres 10n à 10n + 4 (jamais deux fois les mêmes).
fn server(version: &str) -> TestHost {
    let host = TestHost::with_server_session();
    let config = json!({ "version": version }).to_string();
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let calls = Rc::new(Cell::new(0_usize));
    host.http.handle(move |request| {
        if !request.url.contains("/api/music/suggestions") {
            return None;
        }
        calls.set(calls.get() + 1);
        let from = calls.get() * 10;
        let lot: Vec<Value> = (from..from + 5).map(track).collect();
        Some(Ok(json_response(200, &json!({ "tracks": lot }).to_string())))
    });
    host
}

fn page(host: &TestHost, near: bool) -> Value {
    let told = host.ask(
        json!({ "domain": "octave", "type": "pageSuggestions", "playlistId": "pl1",
        "keys": ["jf:t1", "jf:t2", "jf:t3"], "near": near }),
    );
    assert_eq!(told["status"], "ok", "{told}");
    told["data"].clone()
}

fn shown(told: &Value) -> Vec<String> {
    let tracks = told["tracks"].as_array().expect("des titres");
    tracks
        .iter()
        .map(|track| track["key"].as_str().unwrap().to_owned())
        .collect()
}

fn gesture(host: &TestHost, gesture: Value) {
    host.ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": gesture }));
    host.settle();
}

fn asked(host: &TestHost) -> usize {
    sent_to(host, "/api/music/suggestions").len()
}

fn suggested(host: &TestHost) -> Vec<String> {
    let items = queue(host)["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .filter(|item| item["suggested"] == true)
        .map(|item| item["track"]["key"].as_str().unwrap().to_owned())
        .collect()
}

fn lot(from: usize) -> Vec<String> {
    (from..from + 5).map(|n| format!("jf:t{n}")).collect()
}

#[test]
fn la_page_ne_demande_qu_au_bas_de_page_une_fois_et_la_file_lancee_joue_ces_titres() {
    let host = server("1.50.0");
    // La page ouverte, sans descendre : rien n'est demandé.
    assert!(shown(&page(&host, false)).is_empty());
    assert_eq!(asked(&host), 0);
    // Le bas de la page va être vu : UNE demande, même si la page redemande à chaque rendu.
    assert_eq!(page(&host, true)["loading"], true);
    page(&host, true);
    host.settle();
    page(&host, true);
    host.settle();
    assert_eq!(asked(&host), 1);
    let (_, _, body) = &sent_to(&host, "/api/music/suggestions")[0];
    let body = body.clone().unwrap();
    assert_eq!(body["seeds"], json!(["jf:t1", "jf:t2", "jf:t3"]));
    assert_eq!(
        (body["count"].clone(), body["playlistId"].clone()),
        (json!(5), json!("pl1"))
    );
    let told = page(&host, false);
    assert_eq!(shown(&told), lot(10));
    assert_eq!(
        (told["fromQueue"].clone(), told["currentKey"].clone()),
        (json!(false), Value::Null)
    );
    // La lecture lancée depuis la playlist : la file porte CES titres, dans cet ordre, sans rien redemander.
    launch(&host, &[track(1), track(2), track(3)]);
    assert_eq!(suggested(&host), lot(10));
    assert_eq!(asked(&host), 1);
    let told = page(&host, true);
    assert_eq!(shown(&told), lot(10));
    assert_eq!(told["fromQueue"], true);
    // La file les range à part, sous leur rubrique.
    let view = host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["view"].clone();
    assert_eq!(view["contextQueue"].as_array().unwrap().len(), 2);
    assert_eq!(view["suggestedQueue"].as_array().unwrap().len(), 5);
    // Après le dernier titre de la playlist, la lecture passe au premier de la rubrique, qui est marqué.
    for _ in 0..3 {
        gesture(&host, json!({ "type": "advance", "auto": true }));
    }
    assert_eq!(page(&host, false)["currentKey"], "jf:t10");
}

#[test]
fn cinq_puis_cinq_autres_la_page_suit_le_lot_ou_est_la_lecture() {
    let host = server("1.50.0");
    page(&host, true);
    host.settle();
    launch(&host, &[track(1), track(2), track(3)]);
    // Jusqu'à l'avant-dernier titre du lot : cinq autres arrivent, la séance n'en resuggère aucun.
    for _ in 0..6 {
        gesture(&host, json!({ "type": "advance", "auto": true }));
    }
    assert_eq!(asked(&host), 2);
    let (_, _, body) = &sent_to(&host, "/api/music/suggestions")[1];
    let exclude = body.clone().unwrap()["exclude"].clone();
    assert!(
        lot(10)
            .iter()
            .all(|key| exclude.as_array().unwrap().contains(&json!(key)))
    );
    assert_eq!(suggested(&host), [lot(10), lot(20)].concat(), "la file garde tout");
    // La lecture est encore dans le premier lot : la page montre le premier lot.
    let told = page(&host, false);
    assert_eq!((shown(&told), told["currentKey"].clone()), (lot(10), json!("jf:t13")));
    // Elle entre dans le second : la page montre celui-là.
    gesture(&host, json!({ "type": "advance", "auto": true }));
    gesture(&host, json!({ "type": "advance", "auto": true }));
    let told = page(&host, false);
    assert_eq!((shown(&told), told["currentKey"].clone()), (lot(20), json!("jf:t20")));
}

#[test]
fn sans_page_descendue_la_file_demande_a_l_avant_dernier_titre_et_la_page_montre_ce_lot() {
    let host = server("1.50.0");
    launch(&host, &[track(1), track(2), track(3)]);
    assert_eq!(asked(&host), 0);
    gesture(&host, json!({ "type": "advance", "auto": true }));
    assert_eq!((asked(&host), suggested(&host)), (1, lot(10)));
    // La page, descendue ensuite, montre ce que la file porte : aucune demande à elle.
    let told = page(&host, true);
    host.settle();
    assert_eq!((shown(&told), told["fromQueue"].clone()), (lot(10), json!(true)));
    assert_eq!(asked(&host), 1);
}

#[test]
fn la_repetition_cache_la_rubrique_et_retire_les_suggestions_puis_les_rend() {
    let host = server("1.50.0");
    page(&host, true);
    host.settle();
    launch(&host, &[track(1), track(2), track(3)]);
    gesture(&host, json!({ "type": "cycleRepeat" }));
    assert!(suggested(&host).is_empty(), "tout répéter : la playlist seule");
    assert!(shown(&page(&host, true)).is_empty());
    gesture(&host, json!({ "type": "cycleRepeat" }));
    assert!(
        shown(&page(&host, true)).is_empty(),
        "répéter un titre : pas de rubrique"
    );
    // Répétition coupée : les mêmes titres reviennent, sans rien redemander.
    gesture(&host, json!({ "type": "cycleRepeat" }));
    assert_eq!((suggested(&host), shown(&page(&host, true))), (lot(10), lot(10)));
    assert_eq!(asked(&host), 1);
}

#[test]
fn le_reglage_coupe_ou_un_serveur_sans_la_capacite_n_ont_pas_de_rubrique() {
    let old = server("1.49.0");
    assert!(shown(&page(&old, true)).is_empty());
    old.settle();
    assert_eq!(asked(&old), 0, "capacité absente : rien n'est appelé");
    let host = server("1.50.0");
    page(&host, true);
    host.settle();
    launch(&host, &[track(1), track(2), track(3)]);
    assert_eq!(suggested(&host), lot(10));
    // « Lecture continue » coupée : les suggestions à lire quittent la file, la page n'a plus de rubrique.
    let off = json!({ "setting": "continuous", "value": false });
    host.ask(json!({ "domain": "octave", "type": "deviceSettings", "set": off }));
    host.settle();
    assert!(suggested(&host).is_empty());
    let told = page(&host, true);
    host.settle();
    assert!(shown(&told).is_empty());
    assert_eq!(asked(&host), 1, "réglage coupé : rien n'est appelé");
    // Rallumée : la page redemande quand son bas est vu.
    let on = json!({ "setting": "continuous", "value": true });
    host.ask(json!({ "domain": "octave", "type": "deviceSettings", "set": on }));
    page(&host, true);
    host.settle();
    assert_eq!(asked(&host), 2);
    assert_eq!(suggested(&host), lot(20), "et la file de cette playlist prend ce lot");
}

#[test]
fn toucher_un_titre_de_la_rubrique_le_joue_et_la_suite_continue() {
    let host = server("1.50.0");
    page(&host, true);
    host.settle();
    // Rien ne joue : le titre touché lance la playlist (passée) puis le lot, la lecture sur ce titre.
    let tracks = [track(1), track(2), track(3)];
    let told = host.ask(json!({ "domain": "octave", "type": "player", "do": "playSuggestion",
        "playlistId": "pl1", "key": "jf:t12", "tracks": tracks }));
    assert_eq!(told["data"]["snapshot"]["current"]["key"], "jf:t12", "{told}");
    let q = queue(&host);
    assert_eq!(
        (q["cursor"].clone(), q["contextId"].clone()),
        (json!(5), json!("playlist:pl1"))
    );
    let told = page(&host, false);
    assert_eq!((shown(&told), told["currentKey"].clone()), (lot(10), json!("jf:t12")));
    // Dans la file de la playlist : toucher un autre titre de la rubrique y saute.
    let told = host.ask(json!({ "domain": "octave", "type": "player", "do": "playSuggestion",
        "playlistId": "pl1", "key": "jf:t13", "tracks": tracks }));
    assert_eq!(told["data"]["snapshot"]["current"]["key"], "jf:t13");
    host.settle();
    // L'avant-dernier du lot : cinq autres sont arrivés.
    assert_eq!(suggested(&host), [lot(10), lot(20)].concat());
}
