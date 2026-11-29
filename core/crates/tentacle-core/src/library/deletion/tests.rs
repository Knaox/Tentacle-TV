//! La suppression en bibliothèque, PAR LA PORTE : où le compte peut supprimer
//! (serveur qui la déclare, serveur d'avant, direct), le relevé de ce qui se
//! coche, la sélection, les lots — direct et serveur —, l'arrêt.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::rights::{DeletionRights, allowed_in, normalize_item_id, rights_of_policy};
use super::selection::confirmation_preview;
use crate::host::HttpMethod;
use crate::host::testing::{FakeAnswer, TEST_USER_ID, TestHost, json_response, path_and_query};

pub(super) const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccc";

pub(super) fn ask(host: &TestHost, intent: Value) -> Value {
    let mut intent = intent;
    intent["domain"] = json!("library");
    host.ask(intent)
}

fn server_declaring(capabilities: &[&str]) -> TestHost {
    let host = TestHost::with_server_session();
    let config = json!({ "capabilities": capabilities }).to_string();
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host
}

fn progress_events(host: &TestHost) -> Rc<RefCell<Vec<Value>>> {
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["type"] == "deletionProgress" {
            sink.borrow_mut().push(event);
        }
    });
    events
}

#[test]
fn the_policy_says_where_and_identifiers_are_normalized() {
    let policy = json!({ "EnableContentDeletion": false,
        "EnableContentDeletionFromFolders": ["AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA", A, "pas-un-id", 42] });
    let rights = rights_of_policy(Some(&policy));
    assert_eq!(
        rights,
        DeletionRights {
            everywhere: false,
            library_ids: vec![A.to_owned()]
        }
    );
    assert!(allowed_in(&rights, "AAAAAAAA-aaaa-AAAA-aaaa-AAAAAAAAAAAA"));
    assert!(!allowed_in(&rights, B));
    assert_eq!(rights_of_policy(None), DeletionRights::default());
    assert_eq!(normalize_item_id("xyz"), None);
    let six: Vec<String> = (1..=6).map(|n| format!("t{n}")).collect();
    assert_eq!(
        confirmation_preview(&six, 5).more,
        0,
        "six noms valent mieux que cinq et « et 1 autre »"
    );
    assert_eq!(confirmation_preview(&[six.clone(), six].concat(), 5).more, 7);
}

#[test]
fn rights_come_from_the_server_that_declares_them_and_never_from_one_that_does_not() {
    let host = server_declaring(&["library.delete"]);
    host.http.json(
        HttpMethod::Get,
        "/api/library/deletion/rights",
        200,
        &json!({ "everywhere": false, "libraryIds": [A] }).to_string(),
    );
    let reply = ask(&host, json!({ "type": "deletionRights", "libraryId": A }));
    assert_eq!(reply["data"]["allowedHere"], true, "{reply}");
    assert_eq!(reply["data"]["allowedSomewhere"], true);

    let old = server_declaring(&[]);
    let reply = ask(&old, json!({ "type": "deletionRights" }));
    assert_eq!(reply["data"]["allowedSomewhere"], false);
    assert_eq!(
        old.http.count(HttpMethod::Get, "/api/library/deletion/rights"),
        0,
        "aucune requête"
    );
    assert!(
        old.http.urls().iter().all(|url| !url.contains("/Users/Me")),
        "ni par le relais"
    );
}

#[test]
fn in_direct_mode_the_account_policy_is_read_and_a_disabled_account_deletes_nothing() {
    let host = TestHost::with_direct_session();
    let me = json!({ "Id": TEST_USER_ID, "Policy": { "EnableContentDeletion": true } });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    let reply = ask(&host, json!({ "type": "deletionRights", "libraryId": B }));
    assert_eq!(reply["data"]["rights"]["everywhere"], true);
    assert_eq!(reply["data"]["allowedHere"], true);

    let host = TestHost::with_direct_session();
    let me = json!({ "Id": TEST_USER_ID, "Policy": { "EnableContentDeletion": true, "IsDisabled": true } });
    host.http.json(HttpMethod::Get, "/Users/Me", 200, &me.to_string());
    let reply = ask(&host, json!({ "type": "deletionRights" }));
    assert_eq!(reply["data"]["allowedSomewhere"], false);
}

/// Une bibliothèque de trois titres, dont une série vide et un titre refusé.
pub(super) fn answer_library(host: &TestHost) {
    host.http.handle(|request| {
        let url = path_and_query(&request.url);
        (url.contains("Fields=CanDelete,RecursiveItemCount")).then(|| -> FakeAnswer {
            let page = json!({ "TotalRecordCount": 4, "Items": [
                { "Id": A, "Name": "Alpha", "Type": "Movie", "CanDelete": true },
                { "Id": "vide", "Name": "Vide", "Type": "Series", "RecursiveItemCount": 0, "CanDelete": true },
                { "Id": B, "Name": "Bravo", "Type": "Series", "RecursiveItemCount": 3, "CanDelete": true },
                { "Id": C, "Name": "Charlie", "Type": "Movie", "CanDelete": false },
            ] });
            Ok(json_response(200, &page.to_string()))
        })
    });
}

#[test]
fn the_index_covers_the_filtered_library_and_the_selection_follows_it() {
    let host = TestHost::with_direct_session();
    answer_library(&host);
    let filters = json!({ "sortBy": "SortName", "sortOrder": "Ascending", "genreIds": ["g1"] });
    let reply = ask(
        &host,
        json!({ "type": "deletionIndex", "scope": { "kind": "library", "libraryId": "lib", "filters": filters } }),
    );
    let ids: Vec<&str> = reply["data"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [A, B, C], "la série vide n'y paraît pas");
    let url = host.http.last().unwrap().url;
    assert!(
        url.contains("SortBy=SortName&SortOrder=Ascending") && url.contains("&GenreIds=g1"),
        "{url}"
    );
    assert!(
        url.contains("EnableUserData=true") && url.contains("Limit=500&StartIndex=0"),
        "{url}"
    );

    let select = |gesture: Value| ask(&host, json!({ "type": "deletionSelect", "gesture": gesture }))["data"].clone();
    assert_eq!(
        select(json!({ "kind": "toggle", "id": C }))["selected"],
        json!([]),
        "refusé : pas cochable"
    );
    assert_eq!(select(json!({ "kind": "toggle", "id": A }))["selected"], json!([A]));
    // Maj + clic de A à C : la plage prend l'état de C après le geste (coché) ; C, refusé, est sauté.
    assert_eq!(select(json!({ "kind": "range", "id": C }))["selected"], json!([A, B]));
    // Maj + clic sur B, coché : la plage depuis A se décoche.
    assert_eq!(select(json!({ "kind": "range", "id": B }))["selected"], json!([]));
    assert_eq!(select(json!({ "kind": "all" }))["selected"], json!([A, B]));
    assert_eq!(
        select(json!({ "kind": "prune", "present": [B, C] }))["selected"],
        json!([B])
    );
    assert_eq!(select(json!({ "kind": "clear" }))["selected"], json!([]));
    assert_eq!(select(json!({ "kind": "all" }))["selected"], json!([A, B]));
    let preview = ask(&host, json!({ "type": "deletionPreview" }));
    assert_eq!(preview["data"], json!({ "names": ["Alpha", "Bravo"], "more": 0 }));
}

#[test]
fn in_direct_mode_each_title_is_deleted_by_the_account_and_judged_by_jellyfin() {
    let host = TestHost::with_direct_session();
    for (id, status) in [(A, 204), (B, 401), (C, 404)] {
        host.http.json(HttpMethod::Delete, &format!("/Items/{id}"), status, "");
    }
    host.http
        .json(HttpMethod::Delete, "/Items/dddddddddddddddddddddddddddddddd", 500, "");
    let events = progress_events(&host);
    let ids = json!([A, B, C, "dddddddddddddddddddddddddddddddd"]);
    let reply = ask(&host, json!({ "type": "deletionRun", "ids": ids }));
    let summary = &reply["data"];
    assert_eq!(summary["removed"], json!([A, C]), "{reply}");
    assert_eq!(summary["gone"], json!([C]));
    assert_eq!(summary["forbidden"], json!([B]));
    assert_eq!(summary["failed"], json!(["dddddddddddddddddddddddddddddddd"]));
    assert_eq!(summary["skipped"], json!([]));
    assert_eq!(
        host.http.count(HttpMethod::Delete, "/Items"),
        0,
        "jamais `DELETE /Items?ids=`"
    );
    let events = events.borrow();
    assert_eq!(events.len(), 1, "un lot");
    assert_eq!(events[0]["processed"], 4);
    assert_eq!(events[0]["removed"], json!([A, C]));
}

#[test]
fn with_a_server_the_selection_goes_by_batches_and_a_lost_batch_is_tried_again_once() {
    let host = server_declaring(&["library.delete"]);
    let batches: Rc<RefCell<Vec<Value>>> = Rc::default();
    let seen = batches.clone();
    host.http.handle(move |request| {
        if request.method != HttpMethod::Post || !request.url.ends_with("/api/library/deletion") {
            return None;
        }
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
        seen.borrow_mut().push(body.clone());
        // Le premier essai du premier lot se perd.
        if seen.borrow().len() == 1 {
            return Some(Err(crate::host::TransportError::Unreachable));
        }
        let results: Vec<Value> = body["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| json!({ "id": id, "outcome": "deleted" }))
            .collect();
        Some(Ok(json_response(200, &json!({ "results": results }).to_string())))
    });
    let ids: Vec<String> = (0..25).map(|n| format!("{n:032x}")).collect();
    let reply = ask(&host, json!({ "type": "deletionRun", "ids": ids }));
    assert_eq!(reply["data"]["removed"].as_array().unwrap().len(), 25, "{reply}");
    let batches = batches.borrow();
    let sizes: Vec<usize> = batches
        .iter()
        .map(|batch| batch["ids"].as_array().unwrap().len())
        .collect();
    assert_eq!(sizes, [20, 20, 5], "le premier lot rejoué une fois, puis le reste");
}

#[test]
fn a_stop_takes_effect_between_two_batches_and_says_what_was_never_tried() {
    let host = server_declaring(&["library.delete"]);
    let context = host.context();
    host.http.handle(move |request| {
        if !request.url.ends_with("/api/library/deletion") {
            return None;
        }
        // « Arrêter » pendant le premier lot.
        super::run::stop(&context);
        let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
        let results: Vec<Value> = body["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| json!({ "id": id, "outcome": "forbidden" }))
            .collect();
        Some(Ok(json_response(200, &json!({ "results": results }).to_string())))
    });
    let ids: Vec<String> = (0..30).map(|n| format!("{n:032x}")).collect();
    let reply = ask(&host, json!({ "type": "deletionRun", "ids": ids }));
    assert_eq!(reply["data"]["forbidden"].as_array().unwrap().len(), 20);
    assert_eq!(reply["data"]["skipped"].as_array().unwrap().len(), 10);
    assert_eq!(
        ask(&host, json!({ "type": "deletionStop" }))["data"],
        false,
        "plus rien en cours"
    );
}

#[test]
fn in_direct_mode_a_malformed_identifier_never_reaches_an_address() {
    let host = TestHost::with_direct_session();
    let reply = ask(
        &host,
        json!({ "type": "deletionRun", "ids": ["../Users/x", "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"] }),
    );
    assert_eq!(
        reply["data"]["failed"],
        json!(["../Users/x", "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"]),
        "{reply}"
    );
    // Le titre valide part (normalisé), relancé une fois après son échec ; l'autre jamais.
    let urls = host.http.urls();
    assert!(!urls.is_empty(), "{urls:?}");
    assert!(
        urls.iter().all(|url| url.ends_with(&format!("/Items/{A}"))),
        "normalisé, et rien d'autre : {urls:?}"
    );
}

#[test]
fn a_server_that_does_not_declare_it_refuses_the_run() {
    let host = server_declaring(&[]);
    let reply = ask(&host, json!({ "type": "deletionRun", "ids": [A] }));
    assert_eq!(reply["code"], "library_delete_unavailable", "{reply}");
    assert!(host.http.urls().iter().all(|url| !url.contains("/Items/")));
}
