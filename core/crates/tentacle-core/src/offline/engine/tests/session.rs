//! Le cache de session hors ligne (`session.test.ts`) : c'est la durée de vie
//! glissante et la conservation des droits qui décident si un compte reste
//! utilisable hors ligne — ni l'une ni l'autre ne se voit à l'écran avant
//! trente jours.

use serde::Deserialize;

use crate::offline::engine::session::{OfflineCachedSession, SESSION_TTL_MS, clear, get, set};
use crate::offline::engine::testing::database;
use crate::parity;

const USER: &str = "u-123";

fn read(db: &rusqlite::Connection, user_id: &str, now_ms: i64) -> Option<OfflineCachedSession> {
    get(db, user_id, now_ms).expect("la lecture")
}

#[test]
fn written_then_read_back_still_fresh() {
    let db = database();
    set(&db, USER, r#"{"Name":"a"}"#, Some(r#"{"p":1}"#), 1_000).expect("l'écriture");
    assert_eq!(
        read(&db, USER, 2_000),
        Some(OfflineCachedSession {
            profile_json: r#"{"Name":"a"}"#.to_owned(),
            policy_json: Some(r#"{"p":1}"#.to_owned()),
            cached_at: 1_000,
            expires_at: 1_000 + SESSION_TTL_MS,
            expired: false,
        })
    );
    assert_eq!(SESSION_TTL_MS, 2_592_000_000);
}

#[test]
fn it_expires_past_the_ttl_without_destroying_anything() {
    let db = database();
    set(&db, USER, "{}", None, 1_000).expect("l'écriture");
    // À l'échéance exacte, encore fraîche ; une milliseconde plus tard, expirée — et toujours là.
    assert_eq!(
        read(&db, USER, 1_000 + SESSION_TTL_MS).map(|session| session.expired),
        Some(false)
    );
    let late = read(&db, USER, 1_000 + SESSION_TTL_MS + 1).expect("l'entrée est conservée");
    assert!(late.expired);
    assert_eq!((late.profile_json.as_str(), late.policy_json), ("{}", None));
}

#[test]
fn the_ttl_slides_at_each_write() {
    let db = database();
    set(&db, USER, "{}", None, 1_000).expect("l'écriture");
    set(&db, USER, "{}", None, 500_000).expect("la réécriture");
    let session = read(&db, USER, 500_001).expect("présente");
    assert_eq!(
        (session.cached_at, session.expires_at, session.expired),
        (500_000, 500_000 + SESSION_TTL_MS, false)
    );
    // Une entrée expirée redevient fraîche à l'écriture suivante.
    let later = 500_000 + SESSION_TTL_MS + 10;
    assert_eq!(read(&db, USER, later).map(|session| session.expired), Some(true));
    set(&db, USER, "{}", None, later).expect("la réécriture");
    assert_eq!(read(&db, USER, later + 1).map(|session| session.expired), Some(false));
}

#[test]
fn a_write_without_policy_keeps_the_known_policy() {
    // Profil et droits sont rafraîchis par des chemins différents : écrire
    // l'un ne doit pas effacer l'autre.
    let db = database();
    set(&db, USER, "{}", Some(r#"{"droits":true}"#), 1_000).expect("l'écriture");
    set(&db, USER, r#"{"maj":1}"#, None, 2_000).expect("la réécriture");
    let session = read(&db, USER, 3_000).expect("présente");
    assert_eq!(session.profile_json, r#"{"maj":1}"#);
    assert_eq!(session.policy_json.as_deref(), Some(r#"{"droits":true}"#));
    // Des droits nouveaux, eux, remplacent les anciens.
    set(&db, USER, r#"{"maj":2}"#, Some(r#"{"droits":false}"#), 4_000).expect("la réécriture");
    assert_eq!(
        read(&db, USER, 5_000)
            .and_then(|session| session.policy_json)
            .as_deref(),
        Some(r#"{"droits":false}"#)
    );
}

#[test]
fn clear_removes_and_accounts_stay_partitioned() {
    let db = database();
    set(&db, USER, "{}", None, 1_000).expect("l'écriture");
    set(&db, "autre", r#"{"Name":"b"}"#, None, 1_000).expect("l'écriture");

    clear(&db, USER).expect("l'effacement");
    assert_eq!(read(&db, USER, 1_500), None);
    assert_eq!(
        read(&db, "autre", 1_500).map(|session| session.profile_json).as_deref(),
        Some(r#"{"Name":"b"}"#)
    );
    // Effacer ce qui n'existe pas ne casse rien.
    assert!(clear(&db, "inconnu").is_ok());
}

#[test]
fn without_an_entry_there_is_nothing_to_give() {
    assert_eq!(read(&database(), USER, 1_000), None);
}

#[test]
fn the_session_crosses_with_the_names_the_page_reads() {
    let db = database();
    set(&db, USER, r#"{"Name":"a"}"#, None, 1_000).expect("l'écriture");
    let session = read(&db, USER, 2_000).expect("présente");
    assert_eq!(
        serde_json::to_string(&session).expect("la session s'écrit"),
        r#"{"profileJson":"{\"Name\":\"a\"}","policyJson":null,"cachedAt":1000,"expiresAt":2592001000,"expired":false}"#
    );
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Step {
    #[serde(rename_all = "camelCase")]
    Set {
        user_id: String,
        profile_json: String,
        policy_json: Option<String>,
        now_ms: i64,
    },
    #[serde(rename_all = "camelCase")]
    Clear { user_id: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Read {
    user_id: String,
    now_ms: i64,
}

#[derive(Deserialize)]
struct Input {
    steps: Vec<Step>,
    reads: Vec<Read>,
}

/// Des écritures et des effacements rejoués des deux côtés, puis ce que la
/// page reçoit à différentes heures, écrit en JSON.
#[test]
fn the_cache_gives_the_page_what_typescript_gives() {
    let cases = parity::load::<Input, Vec<String>>("offline/engine.session.cases.json");
    assert!(cases.len() >= 15, "le jeu de cas communs est trop mince");
    for case in cases {
        let db = database();
        for step in case.input.steps {
            match step {
                Step::Set {
                    user_id,
                    profile_json,
                    policy_json,
                    now_ms,
                } => set(&db, &user_id, &profile_json, policy_json.as_deref(), now_ms),
                Step::Clear { user_id } => clear(&db, &user_id),
            }
            .expect("le pas du scénario");
        }
        let actual: Vec<String> = case
            .input
            .reads
            .iter()
            .map(|read| serde_json::to_string(&read_at(&db, read)).expect("la session s'écrit"))
            .collect();
        assert_eq!(actual, case.expected, "{}", case.name);
    }
}

fn read_at(db: &rusqlite::Connection, read: &Read) -> Option<OfflineCachedSession> {
    get(db, &read.user_id, read.now_ms).expect("la lecture")
}
