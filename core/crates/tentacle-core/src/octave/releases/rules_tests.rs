//! Ce que l'import d'une sortie décide sans réseau.

use serde_json::{Value, json};

use super::model::{LocalFile, arrival, fraction, pick_lot, playlist_order, recognize_link, size_label};
use super::requests::failure_of;

const MB: u64 = 1024 * 1024;

fn local(name: &str, mime: &str, size: u64) -> LocalFile {
    LocalFile {
        uri: format!("file:///{name}"),
        name: name.to_owned(),
        size,
        mime: mime.to_owned(),
    }
}

#[test]
fn a_lot_keeps_the_music_first_then_the_covers() {
    let all = vec![
        local("cover.PNG", "", 1_000),
        local("01.flac", "", 3 * MB),
        local("notes.txt", "text/plain", 10),
        local("achat.zip", "application/zip", 5 * MB),
        local("géante.jpg", "image/jpeg", 26 * MB),
        local("sans-nom", "audio/mpeg", MB),
    ];
    let lot = pick_lot(all, "fr");
    let names: Vec<&str> = lot.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(names, ["01.flac", "achat.zip", "sans-nom", "cover.PNG"]);
    assert_eq!((lot.ignored, lot.covers, lot.truncated), (2, 1, false));
    let many = (0..120).map(|at| local(&format!("{at}.mp3"), "", 1)).collect();
    let lot = pick_lot(many, "fr");
    assert_eq!((lot.files.len(), lot.truncated, lot.covers), (100, true, 0));
}

#[test]
fn a_size_is_written_as_before() {
    assert_eq!(size_label(0, "fr-FR"), "0 o");
    assert_eq!(size_label(1_536, "fr"), "1.5 Ko");
    assert_eq!(size_label(48 * MB, "fr"), "48 Mo");
    assert_eq!(size_label(48 * MB, "en"), "48 MB");
}

#[test]
fn a_shared_text_gives_its_bandcamp_link_and_no_other() {
    let read = |text: &str| recognize_link(text).map(|link| (link.kind, link.url));
    assert_eq!(
        read("Écoutez ça <https://Artiste.bandcamp.com/album/un-Titre/?from=x#y>"),
        Some(("album".into(), "https://artiste.bandcamp.com/album/un-Titre".into()))
    );
    assert_eq!(
        read("http://a.bandcamp.com/track/b-2"),
        Some(("track".into(), "https://a.bandcamp.com/track/b-2".into()))
    );
    for other in [
        "https://bandcamp.com.pirate.org/album/x",
        "https://a.bandcamp.com/music",
        "https://a.bandcamp.com/album/-x",
        "a.bandcamp.com/album/x",
        "rien",
    ] {
        assert_eq!(read(other), None, "{other}");
    }
}

#[test]
fn the_bar_never_ends_before_the_end() {
    let job = |state: &str| json!({ "state": state });
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} {b}");
    close(fraction(None, 0, 0), 0.02);
    close(fraction(Some(&job("receiving")), 5, 10), 0.45);
    close(fraction(Some(&job("reading")), 10, 10), 0.95);
    close(fraction(Some(&job("reading")), 0, 0), 0.5);
    close(fraction(Some(&job("done")), 0, 10), 1.0);
}

#[test]
fn a_refusal_is_read_from_its_answer() {
    let told = failure_of(409, Some(&json!({ "error": "failed", "received": 12 })));
    assert_eq!((told.received, told.transient), (Some(12), true));
    let quota = failure_of(400, Some(&json!({ "error": "quota" })));
    assert_eq!((quota.refusal.as_str(), quota.transient), ("quota", false));
    assert_eq!(failure_of(400, Some(&json!({ "error": "inconnu" }))).refusal, "failed");
    assert_eq!(failure_of(413, None).refusal, "tooLarge");
    assert!(failure_of(502, None).transient);
}

#[test]
fn tracks_enter_a_playlist_album_by_album_and_only_those_of_this_lot() {
    let album = |ids: &[&str]| json!({ "tracks": ids.iter().map(|id| json!({ "external": { "id": id } })).collect::<Vec<_>>() });
    let file = |name: &str, state: &str, track: Value| json!({ "name": name, "state": state, "trackId": track });
    let job = json!({ "files": [file("b.mp3", "read", json!("t2")), file("a.mp3", "duplicate", json!("t1")), file("x", "refused", Value::Null),
        file("z.mp3", "read", json!("t9"))] });
    let albums = [Some(album(&["t1", "t2", "old"])), None];
    assert_eq!(playlist_order(&job, &albums), ["t1", "t2", "t9"]);
    let zip = json!({ "files": [file("achat.zip", "read", Value::Null)] });
    assert_eq!(
        playlist_order(&zip, &albums),
        ["t1", "t2", "old"],
        "une archive entre en entier"
    );
    let made = json!({ "albums": [{ "external": { "id": "1" } }, { "external": { "id": "2" } }], "focus": { "albumId": "2" } });
    assert_eq!(arrival(&made).unwrap()["external"]["id"], "2");
}
