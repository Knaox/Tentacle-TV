//! Un titre GARDÉ sur l'appareil : aucune négociation, ses pistes vues par le lecteur, sa progression rangée ici.

use serde_json::{Value, json};

use super::{App, as_a_file, film, playing};
use crate::host::testing::TestHost;
use crate::offline::engine::files::FileStore;
use crate::offline::engine::testing::ROOT;
use crate::offline::runtime::testing::use_memory_files;

const PATH: &str = "/racine/media/film1/original-ms1.mkv";

/// Le film gardé jusqu'au bout : le « pilote natif » écrit le fichier, puis le dit.
pub(super) fn with_the_film_kept() -> App {
    let host = TestHost::with_direct_session();
    let files = use_memory_files(&host.context());
    let app = App::on(host, film(0.0), as_a_file());
    let ask = |kind: &str, mut fields: Value| {
        fields["domain"] = json!("offline");
        fields["type"] = json!(kind);
        let reply = app.host.ask(fields);
        assert_eq!(reply["status"], "ok", "{kind} : {reply}");
        reply["data"].clone()
    };
    ask(
        "engineOpen",
        json!({ "dbPath": ":memory:", "mediaRoot": ROOT, "limits": {} }),
    );
    let item = json!({
        "itemId": "film1", "mediaSourceId": "ms1", "variant": "original", "containerExt": "mkv", "expectedSize": 4,
        "kind": "movie", "title": "Mire", "autoDeleteAfterWatch": false,
    });
    let kept = ask("enqueue", json!({ "items": [item], "freeBytes": 64_i64 << 40 }));
    files
        .write_bytes(&format!("{PATH}.part"), b"film")
        .expect("le pilote écrit");
    let done = json!({ "kind": "done", "status": 200 });
    ask(
        "driverOutcome",
        json!({ "fileId": kept["fileIds"][0], "outcome": done }),
    );
    files
        .write_bytes("/racine/media/film1/subs/3-fre.srt", b"1")
        .expect("écrit");
    app
}

pub(super) fn listed() -> Value {
    json!({
        "audio": [{ "id": "1", "language": "fre", "codec": "eac3", "title": "VF" }],
        "subtitles": [{ "id": "1", "language": "fre", "codec": "subrip", "file": "local-0" }],
        "audioOn": "1", "subtitleOn": { "kind": "off" }, "width": 1920,
    })
}

#[test]
fn a_kept_film_opens_from_the_device_and_stores_its_position() {
    let mut app = with_the_film_kept();
    let load = app.open_film();
    assert_eq!((&load["kind"], &load["url"]), (&json!("kept"), &json!(PATH)), "{load}");
    assert_eq!(load["files"][0]["key"], "local-0");
    assert!(app.negotiations().is_empty(), "rien ne se négocie");

    app.report(
        1,
        json!({ "facts": playing(0.0), "tracks": listed(), "notices": [{ "kind": "firstFrame" }] }),
    );
    let kept = app.state()["kept"].clone();
    assert_eq!(
        (kept["audio"].as_array().map(Vec::len), &kept["light"]),
        (Some(1), &json!(false)),
        "{kept}"
    );

    app.plays(1, 600.0);
    app.close();
    let source = app
        .host
        .ask(json!({ "domain": "offline", "type": "localSource", "itemId": "film1" }));
    assert_eq!(source["data"]["positionTicks"], json!(6_000_000_000_i64), "{source}");
}

#[test]
fn a_kept_film_never_hears_of_the_outage_of_jellyfin() {
    let mut app = with_the_film_kept();
    app.open_film();
    app.plays(1, 10.0);
    app.health("down");
    let state = app.state();
    assert_eq!(
        (&state["outage"], &state["holdsErrors"]),
        (&json!(null), &json!(false)),
        "{state}"
    );
}

#[test]
fn a_kept_file_that_is_gone_is_told_without_a_diagnosis() {
    let mut app = with_the_film_kept();
    app.open_film();
    app.falls(1, 0.0, json!({ "kind": "missingFile" }));
    let state = app.state();
    assert_eq!(
        (&state["missingFile"], &state["problem"]),
        (&json!(true), &json!(null)),
        "{state}"
    );
}
