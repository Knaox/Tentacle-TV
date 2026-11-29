//! La PARITÉ de la façade avec la porte JSON : la même intention, posée par
//! `Client::ask` (typée, sans JSON) et par `Core::dispatch` (le JSON des
//! clients React Native), rend la MÊME réponse, au JSON près.
//!
//! Les intentions viennent des cas communs du moteur (`core/parity/`) : des
//! règles de plusieurs domaines, chacune rejouée sur deux cœurs de doublures
//! identiques (l'un par la façade, l'autre par la porte JSON).
//!
//! Et L'ALLER-RETOUR : l'intention écrite par un client Rust se relit telle
//! quelle, la réponse relue de son JSON se réécrit à l'octet — ce qu'il faut
//! à un moteur qui ne vit pas dans le processus de l'interface (un Worker).

use std::path::PathBuf;
use std::rc::Rc;

use serde_json::{Map, Value};
use tentacle_client::json::JsonDoor;
use tentacle_client::transport::LocalBoxFuture;
use tentacle_client::{Client, ConnectivityEvent, DomainIntent, Event, Intent, LibraryIntent, SessionIntent};
use tentacle_core::Core;
use tentacle_core::door::Reply;
use tentacle_core::host::testing::TestHost;

/// Les cas d'un fichier de `core/parity/` : `(nom, entrée)`.
fn cases(file: &str) -> Vec<(String, Value)> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../core/parity")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} illisible", path.display()));
    let parsed: Value = serde_json::from_str(&text).expect("cas communs illisibles");
    parsed["cases"]
        .as_array()
        .expect("`cases` attendu")
        .iter()
        .map(|case| (case["name"].as_str().unwrap_or("").to_owned(), case["input"].clone()))
        .collect()
}

fn door_intent(domain: &str, kind: &str, input: &Value) -> Value {
    let mut intent: Map<String, Value> = input.as_object().cloned().unwrap_or_default();
    intent.insert("domain".to_owned(), Value::from(domain));
    intent.insert("type".to_owned(), Value::from(kind));
    Value::Object(intent)
}

/// La réponse de la façade, mise dans l'enveloppe de la porte.
fn as_reply(answer: Result<tentacle_client::Answer, tentacle_client::Refused>) -> Value {
    match answer {
        Ok(answer) => {
            let json = Reply::Ok(Box::new(answer)).to_json();
            let reread: Reply = serde_json::from_str(&json).expect("réponse illisible depuis son JSON");
            assert_eq!(reread.to_json(), json, "réponse relue ≠ réponse écrite");
            serde_json::from_str(&json).expect("réponse sérialisable")
        }
        Err(refused) => serde_json::json!({ "status": "refused", "code": refused.code }),
    }
}

/// Une intention, des deux côtés, sur deux cœurs identiques.
///
/// Rend `false` quand le cas n'est PAS une intention de la porte : les cas
/// communs d'une règle que le moteur n'expose pas telle quelle (les vues
/// d'extension : `viewDocument`, `viewUnderRoot`…). La façade ne sait pas la
/// lire, et la porte JSON la refuse de même — c'est encore la parité.
fn assert_same(domain: &str, kind: &str, input: &Value, label: &str) -> bool {
    let json = door_intent(domain, kind, input);
    let through_door = TestHost::with_direct_session();
    let door: Value = serde_json::from_str(&through_door.block_on(through_door.core().dispatch(&json.to_string())))
        .expect("réponse de la porte illisible");

    let Ok(intent) = serde_json::from_value::<Intent>(json) else {
        let refused = serde_json::json!({ "status": "refused", "code": "invalid_intent" });
        assert_eq!(door, refused, "la porte JSON lit ce que la façade ne lit pas — {label}");
        return false;
    };
    let written = serde_json::to_string(&intent).expect("intention écrite");
    let reread: Intent = serde_json::from_str(&written).expect("intention illisible depuis son JSON");
    assert_eq!(
        serde_json::to_string(&reread).ok(),
        Some(written),
        "intention relue ≠ écrite — {label}"
    );
    let typed_host = TestHost::with_direct_session();
    let client = Client::over_core(typed_host.core());
    let typed = as_reply(typed_host.block_on(client.ask_raw(intent)));
    assert_eq!(typed, door, "façade ≠ porte JSON — {label}");
    true
}

#[test]
fn la_facade_rend_ce_que_rend_la_porte_json() {
    let files = [
        ("library", "searchScores", "library/search-scores.cases.json"),
        ("library", "searchRank", "library/search-rank.cases.json"),
        (
            "library",
            "connectivityNotice",
            "library/connectivity-notice.cases.json",
        ),
        ("library", "outageView", "library/outage-view.cases.json"),
    ];
    let mut checked = 0;
    for (domain, kind, file) in files {
        for (name, input) in cases(file) {
            assert!(
                assert_same(domain, kind, &input, &format!("{file} — {name}")),
                "intention illisible — {file}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 40, "trop peu de cas rejoués ({checked})");
}

/// Les domaines dont chaque fichier de cas est une intention de la porte, de
/// même nom (`core/parity/<domaine>/<intention>.cases.json`).
#[test]
fn chaque_intention_rejouee_de_discovery_et_extensions_rend_la_meme_chose() {
    let mut checked = 0;
    for domain in ["discovery", "extensions"] {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../core/parity")
            .join(domain);
        let mut files: Vec<_> = std::fs::read_dir(&directory)
            .expect("cas communs absents")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".cases.json"))
            .collect();
        files.sort();
        for file in files {
            let kind = file.trim_end_matches(".cases.json").to_owned();
            for (name, input) in cases(&format!("{domain}/{file}")) {
                if assert_same(domain, &kind, &input, &format!("{domain}/{file} — {name}")) {
                    checked += 1;
                }
            }
        }
    }
    assert!(checked >= 100, "trop peu de cas rejoués ({checked})");
}

#[test]
fn une_intention_de_domaine_rend_la_reponse_de_son_domaine() {
    let host = TestHost::with_direct_session();
    let client = Client::over_core(host.core());
    let answer = host.block_on(client.ask(SessionIntent::Current));
    assert!(answer.is_ok(), "session/current refusée : {answer:?}");
    // L'enveloppe d'une intention de bibliothèque est bien celle de son domaine.
    let (_, input) = cases("library/search-normalize.cases.json").remove(0);
    let intent: LibraryIntent = serde_json::from_value(door_intent("library", "searchNormalize", &input))
        .expect("intention de bibliothèque illisible");
    assert!(matches!(intent.into_intent(), Intent::Library(_)));
}

/// Le moteur joint PAR LE JSON seul — ce que sera un Worker : la porte d'un
/// moteur qui pourrait vivre ailleurs.
struct CoreDoor(Rc<Core>);

impl JsonDoor for CoreDoor {
    fn dispatch(&self, intent_json: String) -> LocalBoxFuture<String> {
        let core = self.0.clone();
        Box::pin(async move { core.dispatch(&intent_json).await })
    }
}

#[test]
fn la_facade_par_le_json_rend_ce_que_rend_la_facade_en_processus() {
    let files = [
        ("library", "searchScores", "library/search-scores.cases.json"),
        ("library", "searchRank", "library/search-rank.cases.json"),
        ("library", "outageView", "library/outage-view.cases.json"),
    ];
    let mut checked = 0;
    for (domain, kind, file) in files {
        for (name, input) in cases(file) {
            let intent: Intent =
                serde_json::from_value(door_intent(domain, kind, &input)).expect("intention illisible");
            let near = TestHost::with_direct_session();
            let in_process = as_reply(near.block_on(Client::over_core(near.core()).ask_raw(intent.clone())));
            let far = TestHost::with_direct_session();
            let (client, sink) = tentacle_client::json::over(CoreDoor(far.core()));
            // Tout évènement que le moteur écrit pendant ce temps se relit.
            far.core()
                .subscribe(move |json| assert!(sink.push(json), "évènement illisible : {json}"));
            let through_json = as_reply(far.block_on(client.ask_raw(intent)));
            assert_eq!(through_json, in_process, "par le JSON ≠ en processus — {file} — {name}");
            checked += 1;
        }
    }
    assert!(checked >= 30, "trop peu de cas rejoués ({checked})");
}

#[test]
fn un_evenement_pousse_en_json_arrive_type_et_un_texte_quelconque_est_ecarte() {
    let host = TestHost::with_direct_session();
    let (client, sink) = tentacle_client::json::over(CoreDoor(host.core()));
    let mut events = client.events();
    let written = serde_json::to_string(&Event::Connectivity(ConnectivityEvent::MigrationEnded)).expect("écrit");
    assert!(sink.push(&written));
    assert!(
        !sink.push("{\"domain\":\"inconnu\"}"),
        "un texte qui n'est pas un évènement est écarté"
    );
    let received = host.block_on(events.next());
    assert!(matches!(
        received,
        Some(Event::Connectivity(ConnectivityEvent::MigrationEnded))
    ));
}
