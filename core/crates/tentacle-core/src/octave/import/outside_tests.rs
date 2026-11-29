//! La part de l'extension dans un import : les lots, ce que dit son opération, le bilan qui en tient compte — puis un
//! import YouTube ENTIER par la porte, derrière un serveur Tentacle et une extension de doublure (« demo ») : la
//! source lue par l'extension, la playlist créée par le cœur, les absents confiés, le bilan.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::flow::report_of;
use super::outside::{Confided, Outcome, batches_of, skipped_of};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

fn absent(index: i64, blocked: Option<&str>) -> Value {
    json!({ "index": index, "title": format!("T{index}"), "artists": ["A"], "position": 0, "sourceBlocked": blocked })
}

fn result(absent: Vec<Value>) -> Value {
    json!({ "playlistId": "pl", "name": "Mix", "source": "youtube", "total": 10, "added": 6, "absent": absent,
        "truncated": false })
}

#[test]
fn les_absents_partent_en_lots_dans_l_ordre_de_la_source() {
    let tracks: Vec<Value> = (0..1_201).map(|index| json!({ "index": index })).collect();
    let batches = batches_of(&tracks, 500);
    assert_eq!(batches.iter().map(Vec::len).collect::<Vec<_>>(), [500, 500, 201]);
    assert_eq!(batches[2][0]["index"], 1_000);
    assert_eq!(batches_of(&[], 500).len(), 0);
}

#[test]
fn ce_que_dit_l_operation_skipped_l_emporte_sur_not_found() {
    let said =
        skipped_of(&json!({ "notFound": [1, 2], "skipped": [{ "index": 2, "reason": "quota" }, { "index": 5 }] }));
    assert_eq!(
        said,
        HashMap::from([(1, "notFound".to_owned()), (2, "quota".to_owned())])
    );
}

#[test]
fn le_bilan_dit_ce_que_l_extension_a_pris_et_pourquoi_le_reste_manque() {
    let absent = vec![
        absent(1, None),
        absent(2, Some("region")),
        absent(3, None),
        absent(4, None),
    ];
    // L'extension a posé deux titres (dont un fichier du compte), n'a pas trouvé le 2 (la source le dit réservé) ni le 4.
    let done = Confided {
        added: 2,
        own: 1,
        outcome: Outcome::Done(HashMap::from([(2, "notFound".to_owned()), (4, "quota".to_owned())])),
        overflow: HashSet::new(),
    };
    let report = report_of(&result(absent.clone()), Some(&done)).expect("un bilan");
    assert_eq!((report.kept, report.total, report.outside_refused), (8, 10, false));
    let parts: Vec<(&str, i64)> = report
        .parts
        .iter()
        .map(|part| (part.part.as_str(), part.count))
        .collect();
    assert_eq!(parts, [("library", 6), ("imported", 1), ("cloud", 1)]);
    let listed: Vec<(i64, &str)> = report.listed.iter().map(|t| (t.index, t.reason.as_str())).collect();
    assert_eq!(listed, [(2, "region"), (4, "quota")]);
    // Refus de toute l'opération : tous les absents, avec la raison de l'opération.
    let refused = Confided {
        outcome: Outcome::Refused(Some("forbidden".to_owned())),
        ..Confided::none()
    };
    let report = report_of(&result(absent.clone()), Some(&refused)).expect("un bilan");
    assert!(report.outside_refused);
    assert!(report.listed.iter().all(|t| t.reason == "notAllowed") && report.listed.len() == 4);
    // Sans extension : le bilan de toujours (les motifs de la source, sinon « aucune extension »).
    let alone = report_of(&result(absent), None).expect("un bilan");
    let reasons: Vec<&str> = alone.listed.iter().map(|t| t.reason.as_str()).collect();
    assert_eq!(reasons, ["noExtension", "region", "noExtension", "noExtension"]);
    assert_eq!(alone.parts.len(), 1);
}

const MUSIC: &str = r#"{ "search": "/music/search", "resolve": "/music/resolve", "importRead": "/music/import/read",
    "importTracks": "/music/import/tracks", "importBatches": true, "importSources": ["youtube"] }"#;
const LINK: &str = "https://music.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG";

fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("octave");
    intent["type"] = json!("import");
    let reply = host.ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    reply["data"].clone()
}

fn sent(host: &TestHost, path: &str) -> Vec<Value> {
    let requests = host.http.requests();
    let bodies = requests.iter().filter(|request| path_and_query(&request.url) == path);
    bodies
        .map(|request| serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or(Value::Null))
        .collect()
}

#[test]
fn un_lien_youtube_se_lit_par_l_extension_et_ses_absents_lui_sont_confies() {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{ "version": "1.50.0" }"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let active = format!(r#"[{{ "pluginId": "demo", "name": "Démo", "configEnabled": true, "music": {MUSIC} }}]"#);
    host.http.json(HttpMethod::Get, "/api/plugins/active", 200, &active);
    host.http.handle(|request| {
        let body = match (request.method, path_and_query(&request.url)) {
            (HttpMethod::Post, "/api/plugins/demo/music/import/read") => {
                r#"{ "source": "youtube", "name": "Mix", "tracks": [{ "title": "A" }, { "title": "B" }, { "title": "C" }],
                    "truncated": false, "artworkUrl": null }"#
            }
            (HttpMethod::Post, "/api/music/import") => r#"{ "jobId": "j1" }"#,
            (HttpMethod::Get, "/api/music/import/j1") => {
                r#"{ "stage": "done", "total": 3, "matched": 3, "found": 1, "result": { "playlistId": "pl", "name": "Mix",
                    "source": "youtube", "total": 3, "added": 1, "truncated": false,
                    "absent": [{ "index": 1, "title": "B", "artists": ["x"], "position": 1 },
                               { "index": 2, "title": "C", "artists": ["x"], "position": 1 }] } }"#
            }
            (HttpMethod::Post, "/api/plugins/demo/music/import/tracks") => r#"{ "operationId": "op1", "accepted": 2 }"#,
            (HttpMethod::Get, "/api/plugins/demo/music/import/tracks/op1") => {
                r#"{ "operationId": "op1", "state": "done", "total": 2, "processed": 2, "added": 1, "notFound": [2] }"#
            }
            _ => return None,
        };
        Some(Ok(json_response(200, body)))
    });
    // La boîte le sait lisible : le contrat de l'extension le dit (l'écran ne passe rien).
    let pasted = ask(&host, json!({ "op": "pasted", "raw": LINK }))["pasted"].clone();
    assert_eq!(
        (pasted["kind"].as_str(), pasted["readable"].as_bool()),
        (Some("url"), Some(true))
    );
    let started = ask(&host, json!({ "op": "start", "input": { "kind": "url", "url": LINK } }));
    assert_eq!(started["jobId"], "j1");
    let core = sent(&host, "/api/music/import");
    assert_eq!(core.len(), 1);
    assert_eq!(
        (core[0]["playlist"]["name"].as_str(), core[0]["keepEmpty"].as_bool()),
        (Some("Mix"), Some(true))
    );
    assert!(
        core[0].get("url").is_none(),
        "le cœur reçoit la playlist lue, pas le lien"
    );
    // Le cœur a fini : l'import en est à l'extension.
    let outside = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    assert_eq!(outside["view"]["phase"], "outside");
    assert_eq!(outside["view"]["outside"]["total"], 2);
    host.settle();
    let confided = sent(&host, "/api/plugins/demo/music/import/tracks");
    assert_eq!(confided.len(), 1);
    assert_eq!(
        (confided[0]["importId"].as_str(), confided[0]["total"].as_i64()),
        (Some("j1"), Some(2))
    );
    let done = ask(&host, json!({ "op": "job", "jobId": "j1" }));
    let report = &done["view"]["report"];
    assert_eq!(done["view"]["phase"], "done", "{done}");
    assert_eq!((report["kept"].as_i64(), report["total"].as_i64()), (Some(2), Some(3)));
    assert_eq!(
        report["parts"],
        json!([{ "part": "library", "count": 1 }, { "part": "cloud", "count": 1 }])
    );
    assert_eq!(report["listed"][0]["index"], 2);
    assert_eq!(report["listed"][0]["reason"], "notFound");
    assert!(done["pollMs"].is_null(), "fini : plus de sondage");
}
