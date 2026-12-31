use super::*;
use crate::storage::{Storage, StorageLocation};

const ME: &str = "http://serveur.test|u1";
const OTHER: &str = "http://serveur.test|u2";

fn storage() -> Storage {
    Storage::open(&StorageLocation::Memory, 0).expect("base en mémoire")
}

#[test]
fn only_the_first_screen_enters_the_mirror() {
    assert!(admitted("home.page"));
    assert!(admitted("home.rows"));
    assert!(admitted("home.row:latest-films"));
    assert!(admitted("octave.home"));
    assert!(!admitted("octave.playlists"), "les playlists du rail : pas au miroir");
    assert!(!admitted("home.row:"), "une rangée sans clé");
    assert!(!admitted("library.cards"));
    assert!(!admitted("octave.album"));
    assert!(!admitted(&format!("home.row:{}", "x".repeat(KEY_MAX + 1))));
    assert!(!admitted("home.row:a\nb"));
}

#[test]
fn the_last_known_answer_comes_back_for_its_session_only() {
    let storage = storage();
    assert!(write(&storage, ME, "home.page", r#"{"rows":[1]}"#, 1_000).unwrap());
    assert_eq!(
        read(&storage, ME, "home.page", 2_000).unwrap().as_deref(),
        Some(r#"{"rows":[1]}"#)
    );
    assert_eq!(
        read(&storage, OTHER, "home.page", 2_000).unwrap(),
        None,
        "jamais la séance d'un autre"
    );
    // La réponse fraîche remplace la précédente.
    assert!(write(&storage, ME, "home.page", r#"{"rows":[2]}"#, 3_000).unwrap());
    assert_eq!(
        read(&storage, ME, "home.page", 3_000).unwrap().as_deref(),
        Some(r#"{"rows":[2]}"#)
    );
}

#[test]
fn an_old_or_oversized_answer_is_never_shown() {
    let storage = storage();
    assert!(write(&storage, ME, "octave.home", "{}", 0).unwrap());
    assert!(read(&storage, ME, "octave.home", MAX_AGE_MS).unwrap().is_some());
    assert_eq!(read(&storage, ME, "octave.home", MAX_AGE_MS + 1).unwrap(), None);
    assert!(!write(&storage, ME, "home.rows", &"x".repeat(MAX_BYTES + 1), 0).unwrap());
    assert!(!write(&storage, ME, "library.cards", "{}", 0).unwrap());
    assert_eq!(read(&storage, ME, "library.cards", 0).unwrap(), None);
}

#[test]
fn a_session_keeps_at_most_its_quota_and_sign_out_forgets_it() {
    let storage = storage();
    for n in 0..(PER_OWNER + 5) {
        assert!(write(&storage, ME, &format!("home.row:r{n}"), "{}", n).unwrap());
    }
    assert!(write(&storage, OTHER, "home.page", "{}", 0).unwrap());
    let kept: i64 = storage
        .run(|db| {
            db.query_row("SELECT COUNT(*) FROM launch_mirror WHERE owner = ?1", [ME], |row| {
                row.get(0)
            })
        })
        .unwrap();
    assert_eq!(kept, PER_OWNER);
    assert_eq!(
        read(&storage, ME, "home.row:r0", 100).unwrap(),
        None,
        "les plus anciennes partent"
    );
    assert!(
        read(&storage, ME, &format!("home.row:r{}", PER_OWNER + 4), 100)
            .unwrap()
            .is_some()
    );
    forget(&storage, ME).unwrap();
    assert_eq!(
        read(&storage, ME, &format!("home.row:r{}", PER_OWNER + 4), 100).unwrap(),
        None
    );
    assert!(
        read(&storage, OTHER, "home.page", 0).unwrap().is_some(),
        "l'autre séance garde la sienne"
    );
}

#[test]
fn an_app_just_updated_never_draws_what_the_one_before_had_kept() {
    let storage = storage();
    let question = r#"{"domain":"library","type":"homeScene"}"#;
    // Ce que la 1.50 a laissé : sa question toute nue, sans le numéro de la forme.
    storage
        .run(|db| {
            let sql = "INSERT INTO launch_mirror (owner, slot, body, saved_at) VALUES (?1, ?2, '{}', 0)";
            db.execute(sql, params![ME, format!("door:{question}")])
        })
        .unwrap();
    assert!(door_slots(&storage, ME, 1).unwrap().is_empty());
    assert!(write(&storage, ME, &door_slot(question), r#"{"pages":[]}"#, 1).unwrap());
    let kept = door_slots(&storage, ME, 1).unwrap();
    assert_eq!(kept, [(question.to_owned(), r#"{"pages":[]}"#.to_owned(), 1)]);
}
