//! Les langues par bibliothèque SANS serveur, par la porte : la page s'ouvre sur la copie de
//! l'appareil, un geste s'y applique et attend, puis part au retour du réseau — sauf si le serveur
//! a changé ailleurs, plus récemment.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

/// Un serveur dont la liste se change entre deux demandes ; il note ce qu'on lui envoie.
struct Server {
    host: TestHost,
    rows: Rc<RefCell<Value>>,
    sent: Rc<RefCell<Vec<String>>>,
}

fn server(rows: Value) -> Server {
    let host = TestHost::with_server_session();
    let rows = Rc::new(RefCell::new(rows));
    let sent: Rc<RefCell<Vec<String>>> = Rc::default();
    let (list, log) = (rows.clone(), sent.clone());
    host.http.handle(move |request| {
        let path = path_and_query(&request.url).to_owned();
        let body = match (request.method, path.as_str()) {
            // Les sondes du retour en ligne (sortie du mode manuel).
            (HttpMethod::Get, "/api/health") => json!({ "status": "ok" }),
            (HttpMethod::Get, _) if path.ends_with("/System/Info/Public") => json!({ "Id": "jellyfin" }),
            (HttpMethod::Get, "/api/preferences/") => list.borrow().clone(),
            (HttpMethod::Get, "/api/preferences/items") => json!([]),
            (HttpMethod::Put, "/api/preferences") => {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or_default();
                log.borrow_mut().push(format!("PUT {body}"));
                json!({ "ok": true })
            }
            (HttpMethod::Delete, _) => {
                log.borrow_mut().push(format!("DELETE {path}"));
                json!({ "success": true })
            }
            (HttpMethod::Get, _) if path.contains("/Views") => json!({ "Items": [
                { "Id": "animes", "Name": "Animés", "CollectionType": "tvshows", "Type": "CollectionFolder" },
                { "Id": "musique", "Name": "Musique", "CollectionType": "music", "Type": "CollectionFolder" }
            ] }),
            _ => return None,
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    Server { host, rows, sent }
}

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("accounts");
    host.ask(intent)
}

fn manual(host: &TestHost, on: bool) {
    host.ask(json!({ "domain": "connectivity", "type": "setManual", "on": on }));
}

fn set_subtitles(host: &TestHost, lang: &str) -> Value {
    ask(
        host,
        json!({ "type": "libraryPrefSet", "libraryId": "animes", "audioLang": "jpn",
                "subtitleLang": lang, "subtitleMode": "always" }),
    )
}

#[test]
fn hors_ligne_la_page_s_ouvre_et_un_geste_attend_puis_part_au_retour() {
    let s =
        server(json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always" }]));
    // En ligne : la photo (préférences et bibliothèques de vidéos, sans la musique).
    let online = ask(&s.host, json!({ "type": "libraryPrefs" }));
    assert_eq!(online["data"]["offline"], false, "{online}");
    assert_eq!(
        online["data"]["libraries"],
        json!([{ "id": "animes", "name": "Animés" }]),
        "{online}"
    );

    manual(&s.host, true);
    let offline = ask(&s.host, json!({ "type": "libraryPrefs" }));
    assert_eq!(offline["data"]["offline"], true, "{offline}");
    assert_eq!(offline["data"]["libraries"][0]["name"], "Animés", "{offline}");
    let held = set_subtitles(&s.host, "eng");
    assert_eq!(held["data"]["offline"], true, "{held}");
    assert_eq!(held["data"]["pending"], 1, "{held}");
    assert_eq!(held["data"]["preferences"][0]["subtitleLang"], "eng", "{held}");
    assert!(
        s.sent.borrow().is_empty(),
        "rien ne part hors ligne : {:?}",
        s.sent.borrow()
    );

    manual(&s.host, false);
    let synced = ask(&s.host, json!({ "type": "libraryPrefsSync" }));
    assert_eq!(synced["type"], "libraryPrefsSync", "{synced}");
    assert_eq!(synced["data"]["pushed"], 1, "{synced}");
    assert_eq!(synced["data"]["remaining"], 0, "{synced}");
    let sent = s.sent.borrow().join(" | ");
    assert!(
        sent.contains(r#""libraryId":"animes""#) && sent.contains(r#""subtitleLang":"eng""#),
        "{sent}"
    );
}

#[test]
fn change_ailleurs_plus_recemment_le_serveur_garde_sa_valeur() {
    let s = server(
        json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always",
                            "updatedAt": 0 }]),
    );
    ask(&s.host, json!({ "type": "libraryPrefs" }));
    manual(&s.host, true);
    set_subtitles(&s.host, "eng");
    // Pendant ce temps, un autre appareil choisit l'allemand — plus tard que le geste.
    *s.rows.borrow_mut() = json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "ger",
                                    "subtitleMode": "always", "updatedAt": i64::MAX / 2 }]);
    manual(&s.host, false);
    let synced = ask(&s.host, json!({ "type": "libraryPrefsSync" }));
    assert_eq!(synced["data"]["keptServer"], 1, "{synced}");
    assert!(s.sent.borrow().is_empty(), "{:?}", s.sent.borrow());
    let after = ask(&s.host, json!({ "type": "libraryPrefs" }));
    assert_eq!(after["data"]["pending"], 0, "{after}");
    assert_eq!(after["data"]["preferences"][0]["subtitleLang"], "ger", "{after}");
}

#[test]
fn un_retrait_hors_ligne_part_au_retour_et_la_page_en_ligne_vide_la_file() {
    let s =
        server(json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always" }]));
    ask(&s.host, json!({ "type": "libraryPrefs" }));
    manual(&s.host, true);
    let reset = ask(&s.host, json!({ "type": "libraryPrefReset", "libraryId": "animes" }));
    assert_eq!(reset["data"]["preferences"], json!([]), "{reset}");
    manual(&s.host, false);
    // La page relue en ligne pousse d'abord ce qui attend.
    let page = ask(&s.host, json!({ "type": "libraryPrefs" }));
    assert_eq!(page["data"]["offline"], false, "{page}");
    assert!(
        s.sent.borrow().join(" ").contains("DELETE /api/preferences/animes"),
        "{:?}",
        s.sent.borrow()
    );
}

#[test]
fn un_titre_garde_prend_la_preference_retenue_hors_ligne() {
    let s =
        server(json!([{ "libraryId": "animes", "audioLang": "jpn", "subtitleLang": "fre", "subtitleMode": "always" }]));
    ask(&s.host, json!({ "type": "libraryPrefs" }));
    manual(&s.host, true);
    set_subtitles(&s.host, "eng");
    let pick = ask(
        &s.host,
        json!({ "type": "localTracks", "itemId": "ep1", "libraryId": "animes",
                "audio": [{ "id": "1", "lang": "fre", "default": true }, { "id": "2", "lang": "jpn" }],
                "subtitles": [{ "id": "1", "lang": "fre" }],
                "sideCars": ["3-eng.srt", "4-fre-forced.srt"] }),
    );
    assert_eq!(pick["type"], "localTracks", "{pick}");
    assert_eq!(pick["data"]["audio"], "2", "{pick}");
    assert_eq!(
        pick["data"]["subtitle"],
        json!({ "kind": "sideCar", "fileName": "3-eng.srt" }),
        "{pick}"
    );
}
