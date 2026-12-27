//! Un titre gardé, lu au disque sans que la page s'en mêle : la base du hors ligne, le banc du lecteur, un faux moteur audio.

use std::collections::HashMap;
use std::rc::Rc;

use serde_json::{Value, json};

use super::under_today_keys;
use crate::octave::offline::kept_renames::renames_of;
use crate::octave::player::rig::{Rig, id, track};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::music::keep::enqueue_music_batch;
use crate::offline::engine::testing::{MemoryFiles, ROOT};
use crate::offline::runtime::announce_changed;
use crate::offline::runtime::local::{stored, with_base};
use crate::offline::runtime::testing::use_memory_files;

const PLENTY: i64 = 64 * 1024 * 1024 * 1024;

/// Un téléphone dont la base est ouverte, et ce titre en route vers l'appareil.
fn phone_keeping(n: usize) -> (Rig, Rc<MemoryFiles>) {
    keeping_at(ROOT, n)
}

fn keeping_at(root: &str, n: usize) -> (Rig, Rc<MemoryFiles>) {
    let rig = Rig::new(3);
    let context = rig.host.context();
    let files = use_memory_files(&context);
    let opened = rig.host.ask(
        json!({ "domain": "offline", "type": "engineOpen", "dbPath": ":memory:", "mediaRoot": root, "limits": {} }),
    );
    assert_eq!(opened["status"], "ok", "{opened}");
    let item = json!([{
        "trackKey": format!("jf:{}", id(n)), "origin": "library",
        "sourcePath": format!("/api/downloads/original/{0}?mediaSourceId={0}", id(n)),
        "variant": "original", "preset": null, "containerExt": "flac", "expectedSize": 3, "estimatedSize": null,
        "title": format!("Titre {n}"), "artist": null, "album": null, "albumKey": null, "discNumber": null,
        "trackNumber": null, "durationMs": 180_000, "artworkPath": null, "trackJson": "{}",
    }]);
    let user = context.session.user_id().expect("un compte");
    with_base(&context, |opened| {
        let items = serde_json::from_value(item).expect("un titre à garder");
        let outcome = enqueue_music_batch(opened.engine.db(), &user, items, PLENTY, 0, 0, None);
        assert!(outcome.is_ok_and(|outcome| outcome.accepted));
        Ok(())
    })
    .expect("la base est ouverte");
    rig.engine(json!({ "type": "attach", "absoluteSources": true, "scope": "app" }));
    (rig, files)
}

/// Le transfert arrive au bout : le fichier est là, la base le dit complet.
fn arrives(rig: &Rig, files: &MemoryFiles) -> String {
    arrives_at(ROOT, rig, files)
}

fn arrives_at(root: &str, rig: &Rig, files: &MemoryFiles) -> String {
    let context = rig.host.context();
    let path = with_base(&context, |opened| {
        let db = opened.engine.db();
        stored(db.execute("UPDATE files SET status = 'complete', bytes_done = 3", []))?;
        stored(db.query_row("SELECT rel_path FROM files", [], |row| row.get::<_, String>(0)))
    })
    .expect("un fichier");
    let path = format!("{root}/{path}");
    files.write_bytes(&path, b"abc").expect("écrit");
    announce_changed(&context);
    rig.host.settle();
    path
}

/// Ce que le moteur audio a reçu : l'ordre, et le fichier de la source s'il y en a un.
fn orders(rig: &Rig) -> Vec<(String, Value)> {
    rig.events
        .borrow_mut()
        .drain(..)
        .filter(|event| event["type"] == "engine")
        .map(|event| {
            let command = &event["command"];
            (
                command["command"].as_str().unwrap_or("?").to_owned(),
                command["source"]["kept"]["localUri"].clone(),
            )
        })
        .collect()
}

/// Les départs demandés au moteur audio : au disque ou non, et à quelle place.
fn starts(rig: &Rig) -> Vec<(bool, Value)> {
    rig.events
        .borrow_mut()
        .drain(..)
        .filter(|event| event["type"] == "engine" && event["command"]["command"] == "play")
        .map(|event| {
            let command = &event["command"];
            (!command["source"]["kept"].is_null(), command["startMs"].clone())
        })
        .collect()
}

fn play(rig: &Rig) {
    plays(rig, &[0, 1]);
}

fn plays(rig: &Rig, tracks: &[usize]) {
    let tracks: Vec<Value> = tracks.iter().map(|n| track(*n)).collect();
    rig.act(json!({ "do": "playList", "tracks": tracks, "index": 0, "contextId": "album:a" }));
}

#[test]
fn a_kept_track_is_read_from_the_disk() {
    let (rig, files) = phone_keeping(0);
    let path = arrives(&rig, &files);
    orders(&rig);
    play(&rig);
    assert_eq!(orders(&rig)[0], ("play".to_owned(), json!(format!("file://{path}"))));
}

/// Sur un téléphone, le disque EST une adresse `file://` : elle part telle quelle, une seule fois.
#[test]
fn the_disk_of_a_phone_is_already_an_address() {
    let root = "file:///data/user/0/app/files/offline";
    let (rig, files) = keeping_at(root, 0);
    let path = arrives_at(root, &rig, &files);
    orders(&rig);
    play(&rig);
    assert!(path.starts_with(root));
    assert_eq!(orders(&rig)[0], ("play".to_owned(), json!(path)));
}

fn fails(rig: &Rig, n: usize) {
    rig.engine_state("error", &format!("jf:{}", id(n)), 0);
    rig.host.settle();
}

/// La copie que le lecteur n'ouvre pas : le serveur prend la suite à la même seconde. S'il échoue aussi, on le dit et le
/// titre suivant part.
#[test]
fn a_copy_that_will_not_open_hands_over_to_the_server() {
    let (rig, files) = phone_keeping(0);
    arrives(&rig, &files);
    play(&rig);
    rig.engine_state("playing", &format!("jf:{}", id(0)), 30_000);
    orders(&rig);
    fails(&rig, 0);
    assert_eq!(starts(&rig), [(false, json!(30_000.0))]);
    fails(&rig, 0);
    assert_eq!(rig.state()["snapshot"]["error"], "noSource");
    assert!(starts(&rig).is_empty(), "le temps de le lire");
    rig.host.advance(1_500);
    assert_eq!(starts(&rig), [(false, json!(0.0))]);
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 1");
}

/// Hors ligne, sans serveur : la suite d'abord, puis l'arrêt après trois titres muets — jamais une ronde.
#[test]
fn without_a_server_the_queue_moves_on_and_never_loops() {
    let (rig, files) = phone_keeping(5);
    arrives(&rig, &files);
    plays(&rig, &[5, 6, 7, 5]);
    orders(&rig);
    fails(&rig, 5);
    assert_eq!(rig.state()["snapshot"]["error"], "noSource");
    for _ in 0..10 {
        rig.host.advance(1_500);
    }
    assert!(starts(&rig).is_empty(), "ni la copie refusée, ni un titre sans source");
    assert_eq!(rig.state()["snapshot"]["current"]["title"], "Titre 7");
    assert_eq!(rig.state()["snapshot"]["phase"], "error");
}

#[test]
fn a_paused_copy_that_will_not_open_stays_paused() {
    let (rig, files) = phone_keeping(0);
    arrives(&rig, &files);
    play(&rig);
    rig.engine_state("playing", &format!("jf:{}", id(0)), 30_000);
    rig.act(json!({ "do": "pause" }));
    orders(&rig);
    rig.engine_state("error", &format!("jf:{}", id(0)), 0);
    rig.host.settle();
    let names: Vec<String> = orders(&rig).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names.last().map(String::as_str), Some("pause"), "{names:?}");
    fails(&rig, 0);
    rig.host.advance(10_000);
    assert!(starts(&rig).is_empty(), "en pause, rien ne repart seul");
}

#[test]
fn a_copy_that_ends_while_listening_takes_over() {
    let (rig, files) = phone_keeping(0);
    play(&rig);
    rig.engine_state("playing", &format!("jf:{}", id(0)), 30_000);
    assert!(
        orders(&rig).iter().all(|(_, local)| local.is_null()),
        "en route : le serveur"
    );
    let path = arrives(&rig, &files);
    assert_eq!(
        orders(&rig),
        [("swapSource".to_owned(), json!(format!("file://{path}")))],
        "le fichier prend la suite, à la même position"
    );
    // Rien n'a changé dans l'ensemble des copies : rien ne se redit.
    announce_changed(&rig.host.context());
    rig.host.settle();
    assert!(orders(&rig).is_empty());
}

#[test]
fn a_file_that_left_the_disk_is_read_from_the_server() {
    let (rig, files) = phone_keeping(0);
    let path = arrives(&rig, &files);
    files.remove(&path).expect("effacé");
    // La base ne sait pas encore ce que l'appareil a perdu ; un autre compte, ou un relevé, relit tout.
    rig.host
        .context()
        .with_state(|octave: &mut crate::octave::state::OctaveState| octave.listening.kept.forget());
    announce_changed(&rig.host.context());
    rig.host.settle();
    orders(&rig);
    play(&rig);
    assert!(orders(&rig)[0].1.is_null());
}

#[test]
fn a_track_kept_under_yesterdays_key_answers_under_todays() {
    let pending = json!([{ "externalId": "ytm:t:1", "formerIds": ["imp:a"],
        "track": { "key": "ext:demo:ytm:t:1", "external": { "pluginId": "demo", "id": "ytm:t:1" }, "title": "Marge" } }]);
    let renames = renames_of(pending.as_array().expect("une liste"));
    let mut sources = HashMap::from([("ext:demo:imp:a".to_owned(), json!("hier"))]);
    under_today_keys(&mut sources, &renames);
    assert_eq!(sources["ext:demo:ytm:t:1"], json!("hier"));
    let mut both = HashMap::from([
        ("ext:demo:imp:a".to_owned(), json!("hier")),
        ("ext:demo:ytm:t:1".to_owned(), json!("aujourd'hui")),
    ]);
    under_today_keys(&mut both, &renames);
    assert_eq!(both["ext:demo:ytm:t:1"], json!("aujourd'hui"));
}

#[test]
fn the_kept_cover_goes_with_the_track() {
    let kept: super::OfflineMusicTrack = serde_json::from_value(json!({
        "fileId": 1, "itemId": "a", "trackKey": "jf:a", "origin": "library", "variant": "original", "preset": null,
        "status": "complete", "errorCode": null, "pausedByUser": false, "bytesDone": 3, "expectedSize": 3,
        "title": "Marge", "artist": null, "album": null, "albumKey": null, "discNumber": null, "trackNumber": null,
        "durationMs": 1_000, "coverRel": "media/a/cover.jpg", "sourcePath": null, "trackJson": "{}", "createdAt": 0,
        "relPath": "media/a/audio original.flac",
    }))
    .expect("un titre gardé");
    let addresses = |root: &str| {
        let source = super::source_of(&kept, &format!("{root}media/a/audio original.flac"));
        (
            source["kept"]["localUri"].as_str().unwrap_or("?").to_owned(),
            source["kept"]["coverUri"].as_str().unwrap_or("?").to_owned(),
        )
    };
    let under = |root: &str| {
        (
            format!("{root}media/a/audio%20original.flac"),
            format!("{root}media/a/cover.jpg"),
        )
    };
    assert_eq!(addresses("/doc du poste/"), under("file:///doc%20du%20poste/"));
    // Sur un téléphone, la racine est déjà une adresse, déjà échappée : elle ne l'est pas deux fois, la suite l'est.
    assert_eq!(
        addresses("file:///App%20Data/offline/"),
        under("file:///App%20Data/offline/")
    );
}
