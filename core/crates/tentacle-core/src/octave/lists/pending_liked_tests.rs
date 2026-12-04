//! « Titres likés » et ses attentes : les cas de `pendingMerge.test.ts`, puis la parité avec le TypeScript
//! (`mergeLiked.parity.test.ts`, cas communs `core/parity/octave/merge-liked.cases.json`) par la PORTE.

use serde_json::{Value, json};

use super::pending_liked::merge_liked;
use crate::host::testing::TestHost;
use crate::parity;

fn library(id: &str, recording: Option<&str>) -> Value {
    json!({ "key": format!("jf:{id}"), "jellyfinId": id, "title": format!("Titre {id}"), "artists": [{ "name": "A" }],
        "mbids": { "recording": recording }, "availability": "library", "favorite": true })
}

fn waiting(id: &str, kind: &str, state: &str, recording: Option<&str>) -> Value {
    json!({ "operationId": format!("op-{id}"), "externalId": id, "kind": kind, "playlistId": null, "position": null,
        "state": state, "createdAt": 1, "track": { "key": format!("ext:demo:{id}"), "jellyfinId": null,
        "external": { "pluginId": "demo", "id": id }, "title": format!("Autre {id}"), "artists": [{ "name": "B" }],
        "mbids": { "recording": recording }, "availability": "remote", "favorite": false } })
}

#[test]
fn l_attente_parait_en_tete_coeur_plein_et_cede_sa_place_a_son_jumeau() {
    let rows = merge_liked(&[library("a", None)], &[waiting("r1", "like", "pending", None)]);
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["rowKey"].as_str()).collect();
    assert_eq!(keys, ["pending:op-r1", "jf:a"]);
    assert_eq!(
        (
            rows[0]["track"]["availability"].as_str(),
            rows[0]["track"]["favorite"].as_bool()
        ),
        (Some("pending"), Some(true))
    );
    let rec = "5b11f4ce-a62d-471e-81fc-a69a8278c7da";
    let rows = merge_liked(
        &[library("a", Some(rec))],
        &[waiting("r1", "like", "pending", Some(rec))],
    );
    assert_eq!(rows.len(), 1, "jamais deux fois");
    let rows = merge_liked(
        &[],
        &[
            waiting("p", "playlistAdd", "pending", None),
            waiting("f", "like", "failed", None),
        ],
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]["pending"],
        json!({ "operationId": "op-f", "failed": true, "note": null })
    );
}

#[test]
fn les_likes_en_attente_rendent_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Value, Value>("octave/merge-liked.cases.json");
    assert!(cases.len() >= 40, "trop peu de cas : {}", cases.len());
    for case in cases {
        let ask = json!({ "domain": "octave", "type": "page", "op": "mergeLiked",
            "liked": case.input["liked"], "pending": case.input["pending"] });
        let told = host.ask(ask)["data"]["likedRows"].clone();
        assert_eq!(told, case.expected, "« {} »", case.name);
    }
}

#[test]
fn une_attente_de_playlist_prend_sa_place_et_un_doublon_confirme_garde_la_sienne() {
    use super::pending_playlist::merge_playlist;
    let entry = |id: &str, position: u32| json!({ "entryId": format!("e-{id}"), "position": position, "track": library(id, None) });
    let entries = [entry("a", 0), entry("c", 2), entry("b", 1)];
    let mut x = waiting("x", "playlistAdd", "pending", None);
    (x["playlistId"], x["position"]) = (json!("pl"), json!(1));
    let mut y = waiting("y", "playlistAdd", "pending", None);
    y["playlistId"] = json!("pl");
    let mut z = waiting("z", "playlistAdd", "pending", None);
    (z["playlistId"], z["position"]) = (json!("autre"), json!(0));
    let rows = merge_playlist(&entries, &[x, y, z], "pl");
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["rowKey"].as_str()).collect();
    assert_eq!(keys, ["e-a", "pending:op-x", "e-b", "e-c", "pending:op-y"]);
    assert!(rows[1]["entryId"].is_null());
    // Un titre déjà là ne s'y montre pas deux fois, sauf un doublon CONFIRMÉ.
    let mut dup = waiting("r", "playlistAdd", "pending", None);
    (dup["playlistId"], dup["track"]) = (json!("pl"), library("a", None));
    assert_eq!(merge_playlist(&entries[..1], std::slice::from_ref(&dup), "pl").len(), 1);
    dup["duplicate"] = json!(true);
    assert_eq!(merge_playlist(&entries[..1], &[dup], "pl").len(), 2);
}

#[test]
fn une_playlist_et_ses_attentes_rendent_ce_que_rend_le_typescript() {
    let host = TestHost::new();
    let cases = parity::load::<Value, Value>("octave/merge-playlist.cases.json");
    assert!(cases.len() >= 40, "trop peu de cas : {}", cases.len());
    for case in cases {
        let ask = json!({ "domain": "octave", "type": "page", "op": "mergePlaylist", "entries": case.input["entries"],
            "pending": case.input["pending"], "playlistId": case.input["playlistId"] });
        let told = host.ask(ask)["data"]["likedRows"].clone();
        assert_eq!(told, case.expected, "« {} »", case.name);
    }
}

/// Vague 4L, L-8 : une demande « en tête » se lit dans le temps — les cas de `pendingMerge.test.ts`.
#[test]
fn une_demande_en_tete_passe_sous_ce_qui_est_ajoute_apres_elle() {
    use super::pending_playlist::merge_playlist;
    let entry = |id: &str, position: u32, added: u64| {
        json!({ "entryId": format!("e-{id}"), "position": position, "track": library(id, None),
            "stats": { "addedAt": added, "plays": 0, "lastPlayedAt": null } })
    };
    let entries = [entry("n", 0, 300), entry("a", 1, 100), entry("b", 2, 50)];
    let on_top = |id: &str, created: u64| {
        let mut item = waiting(id, "playlistAdd", "pending", None);
        (item["playlistId"], item["position"], item["createdAt"]) = (json!("pl"), json!(0), json!(created));
        item
    };
    let keys = |rows: Vec<Value>| -> Vec<String> {
        rows.iter()
            .filter_map(|row| row["rowKey"].as_str().map(str::to_owned))
            .collect()
    };
    // Avant : l'attente restait au-dessus de N, ajouté en tête APRÈS elle.
    assert_eq!(
        keys(merge_playlist(&entries, &[on_top("p", 200)], "pl")),
        ["e-n", "pending:op-p", "e-a", "e-b"]
    );
    assert_eq!(
        keys(merge_playlist(&entries, &[on_top("old", 75)], "pl")),
        ["e-n", "e-a", "pending:op-old", "e-b"]
    );
    // Deux demandes en tête : la plus récente au-dessus.
    assert_eq!(
        keys(merge_playlist(&entries, &[on_top("p1", 310), on_top("p2", 320)], "pl")),
        ["pending:op-p2", "pending:op-p1", "e-n", "e-a", "e-b"]
    );
    // Sans date : la position telle quelle.
    let bare: Vec<Value> = entries
        .iter()
        .map(|entry| {
            let mut entry = entry.clone();
            entry.as_object_mut().map(|object| object.remove("stats"));
            entry
        })
        .collect();
    assert_eq!(
        keys(merge_playlist(&bare, &[on_top("p", 200)], "pl")),
        ["pending:op-p", "e-n", "e-a", "e-b"]
    );
    // À la fin : dans l'ordre des demandes.
    let (mut x, mut y) = (on_top("x", 310), on_top("y", 320));
    (x["position"], y["position"]) = (Value::Null, Value::Null);
    assert_eq!(
        keys(merge_playlist(&entries, &[y, x], "pl")),
        ["e-n", "e-a", "e-b", "pending:op-x", "pending:op-y"]
    );
}
