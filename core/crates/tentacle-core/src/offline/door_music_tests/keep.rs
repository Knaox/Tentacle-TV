//! Garder un lot de titres, le lister, lire la copie, le retirer, tenir les
//! collections à jour — par la porte.

use serde_json::json;

use super::kit::{Bench, EXTERNAL_ID, EXTERNAL_KEY, JF, album, external, keep, list, source, track, transfer, types};
use crate::offline::engine::files::FileStore;

const FINAL: &str = "/racine/media/0123456789abcdef0123456789abcdef/audio-original.flac";

#[test]
fn a_batch_refused_for_lack_of_space_touches_nothing() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    let fields = json!({ "items": [track(), external()], "freeBytes": 1_000, "collection": album(&["a"]) });
    let outcome = bench.ask("musicEnqueue", fields);
    assert_eq!(
        outcome,
        json!({ "accepted": false, "neededBytes": 5_000_003, "freeBytes": 1_000, "fileIds": [] })
    );
    assert!(bench.events().is_empty(), "ni file relancée, ni liste à relire");
    assert_eq!(list(&bench), json!({ "tracks": [], "collections": [] }));
}

#[test]
fn an_invalid_batch_is_refused_with_its_stable_code() {
    let bench = Bench::server();
    bench.open(json!({}));
    let mut elsewhere = track();
    elsewhere["sourcePath"] = json!("https://ailleurs.exemple/a.flac");
    let refused = |items| bench.reply("musicEnqueue", json!({ "items": items, "freeBytes": 1 }))["code"].clone();
    assert_eq!(refused(json!([elsewhere])), "invalid-item");
    assert_eq!(refused(json!([])), "empty-batch");
}

#[test]
fn an_accepted_batch_is_queued_with_its_source_path_and_its_collection() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    let outcome = keep(&bench, json!([track(), external()]), album(&[EXTERNAL_KEY, "jf:x"]));
    assert_eq!(outcome["accepted"], true);
    let events = bench.events();
    assert_eq!(&types(&events)[..2], ["changed", "transfer"]);
    // Le média se tire du chemin que la page a donné, sur le serveur Tentacle.
    let (file, request) = transfer(&events);
    assert_eq!(file, outcome["fileIds"][0]);
    let url = format!("https://tentacle.test/api/downloads/original/{JF}?mediaSourceId={JF}");
    assert_eq!(request["url"], json!(url));

    let kept = list(&bench);
    let tracks = kept["tracks"].as_array().expect("des titres");
    let ids: Vec<&str> = tracks.iter().filter_map(|track| track["itemId"].as_str()).collect();
    // Rangés par album : « Piano » avant « Sillon ». Une clé `ext:` : l'empreinte du TypeScript.
    assert_eq!(ids, [JF, EXTERNAL_ID]);
    assert_eq!(tracks[0]["status"], "downloading");
    // Le lecteur d'Octave résout la copie sans redemander : le chemin relatif à la racine.
    assert_eq!(tracks[0]["relPath"], json!(format!("media/{JF}/audio-original.flac")));
    assert_eq!(
        tracks[1]["relPath"],
        json!(format!("media/{EXTERNAL_ID}/audio-original.audio"))
    );
    assert_eq!(
        tracks[0]["preparing"], true,
        "le serveur prépare tant qu'aucune réponse n'est venue"
    );
    assert_eq!(
        tracks[1]["sourcePath"],
        "/api/plugins/sillon/music/offline/ytm%3At%3AdQw4w9WgXcQ"
    );
    assert_eq!(
        (&tracks[1]["status"], &tracks[1]["origin"]),
        (&json!("queued"), &json!("external"))
    );
    let collections = kept["collections"].as_array().expect("des collections");
    assert_eq!(collections.len(), 1);
    assert_eq!(collections[0]["trackKeys"], json!([EXTERNAL_KEY, "jf:x"]));
    // Les films ne voient pas la musique.
    assert_eq!(bench.ask("list", json!({})), json!([]));
}

#[test]
fn the_kept_copy_is_read_from_the_disk_and_null_once_it_is_gone() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    let file = keep(&bench, json!([track()]), json!(null))["fileIds"][0]
        .as_i64()
        .expect("un fichier");
    assert_eq!(source(&bench, &format!("jf:{JF}")), json!(null), "pas encore complet");
    let (_, request) = transfer(&bench.events());
    bench.deliver(file, &request, b"abc");
    assert_eq!(source(&bench, &format!("jf:{JF}")), json!(FINAL));
    assert_eq!(
        source(&bench, "jf:ffffffffffffffffffffffffffffffff"),
        json!(null),
        "rien de gardé"
    );

    // Effacé hors de l'app : `null`, et le titre passe en défaut.
    bench.files.remove(FINAL).expect("effacé");
    assert_eq!(source(&bench, &format!("jf:{JF}")), json!(null));
    let kept = list(&bench);
    assert_eq!(
        (&kept["tracks"][0]["status"], &kept["tracks"][0]["errorCode"]),
        (&json!("error"), &json!("missing"))
    );
}

#[test]
fn removing_takes_the_files_and_the_collection() {
    let bench = Bench::server();
    bench.open(json!({}));
    let outcome = keep(&bench, json!([track(), external()]), album(&["a"]));
    let (first, request) = transfer(&bench.events());
    bench.deliver(first, &request, b"abc");
    assert!(bench.files.exists(FINAL));
    bench.events();

    // Le second est en vol : il est annulé, le pilote attendu, puis retiré.
    let reply = bench.ask_later(
        "musicRemove",
        json!({ "fileIds": outcome["fileIds"], "collectionKey": "album:jf:a1" }),
    );
    // Le premier retrait annonce `changed`, puis l'annulation du second part au pilote.
    let events = bench.events();
    let signal = events
        .iter()
        .find(|event| event["type"] == "signal")
        .expect("l'annulation part au pilote");
    assert_eq!(signal["flags"]["cancel"], true);
    bench.outcome(
        signal["fileId"].as_i64().expect("un fichier"),
        json!({ "kind": "canceled" }),
    );
    bench.host.advance(50);
    let answer = reply.borrow().clone().expect("la réponse est arrivée");
    assert_eq!(answer["status"], "ok", "{answer}");
    assert_eq!(list(&bench), json!({ "tracks": [], "collections": [] }));
    assert!(!bench.files.exists(FINAL));
    assert_eq!(types(&bench.events()).last(), Some(&"changed"));
}

#[test]
fn collections_are_rewritten_and_erased_by_the_upkeep() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.events();
    let save = |collections| bench.ask("musicSaveCollections", collections);
    save(json!({ "save": [album(&["jf:2", "jf:1"])], "remove": [] }));
    bench.host.advance(10);
    let mut playlist = album(&["jf:3"]);
    playlist["key"] = json!("playlist:p1");
    playlist["kind"] = json!("playlist");
    save(json!({ "save": [album(&["jf:1", "jf:2"]), playlist], "remove": [] }));
    assert_eq!(types(&bench.events()), ["changed", "changed"]);
    let collections = list(&bench)["collections"].clone();
    assert_eq!(collections.as_array().map(Vec::len), Some(2));
    let rewritten = collections
        .as_array()
        .and_then(|all| all.iter().find(|one| one["key"] == "album:jf:a1"))
        .expect("l'album");
    assert_eq!(rewritten["trackKeys"], json!(["jf:1", "jf:2"]), "{collections}");
    save(json!({ "save": [], "remove": ["album:jf:a1", "inconnue"] }));
    let left = list(&bench)["collections"].clone();
    assert_eq!(left.as_array().map(Vec::len), Some(1));
    assert_eq!(left[0]["key"], "playlist:p1");
}
