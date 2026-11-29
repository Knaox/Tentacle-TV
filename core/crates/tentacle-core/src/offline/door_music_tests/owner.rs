//! La musique gardée appartient au compte de l'APPAREIL : un profil n'en lit
//! rien et n'y écrit rien ; deux comptes partagent un fichier, chacun ne voit
//! que ce qu'il a gardé.

use serde_json::json;

use super::kit::{Bench, JF, album, keep, list, source, track, transfer};
use crate::host::testing::TEST_USER_ID;
use crate::offline::door_local_tests::kit::{PROFILE, enter_profile, leave_profile};
use crate::offline::engine::files::FileStore;

const FINAL: &str = "/racine/media/0123456789abcdef0123456789abcdef/audio-original.flac";

fn switch_account(bench: &Bench, user_id: &str) {
    let platform = &bench.host.platform;
    platform.set_item("tentacle_token", "jeton-factice-de-l-autre");
    platform.set_item("tentacle_user", &json!({ "Id": user_id, "Name": "Autre" }).to_string());
    bench.host.ask(json!({ "domain": "session", "type": "restore" }));
}

#[test]
fn a_profile_session_sees_nothing_and_writes_nothing() {
    let bench = Bench::server();
    bench.open(json!({}));
    keep(&bench, json!([track()]), album(&[&format!("jf:{JF}")]));
    enter_profile(&bench);
    bench.events();

    assert_eq!(list(&bench), json!({ "tracks": [], "collections": [] }));
    assert_eq!(source(&bench, &format!("jf:{JF}")), json!(null));
    let refused = json!({ "status": "refused", "code": "offline_profile_session" });
    let writes = [
        ("musicEnqueue", json!({ "items": [track()], "freeBytes": 1 })),
        ("musicRemove", json!({ "fileIds": [1], "collectionKey": "album:jf:a1" })),
        ("musicSaveCollections", json!({ "save": [], "remove": ["album:jf:a1"] })),
    ];
    for (kind, fields) in writes {
        assert_eq!(bench.reply(kind, fields), refused, "{kind}");
    }
    assert!(bench.events().is_empty());

    leave_profile(&bench);
    let kept = list(&bench);
    assert_eq!(kept["tracks"].as_array().map(Vec::len), Some(1));
    assert_eq!(kept["collections"].as_array().map(Vec::len), Some(1));
}

#[test]
fn two_accounts_share_a_file_each_seeing_only_what_it_kept() {
    let bench = Bench::server();
    bench.open(json!({}));
    let first = keep(&bench, json!([track()]), json!(null))["fileIds"][0].clone();
    let (file, request) = transfer(&bench.events());
    bench.deliver(file, &request, b"abc");
    switch_account(&bench, PROFILE);
    assert_eq!(list(&bench), json!({ "tracks": [], "collections": [] }));
    let second = keep(&bench, json!([track()]), album(&["x"]))["fileIds"][0].clone();
    assert_eq!(second, first, "un seul fichier");
    assert_eq!(list(&bench)["tracks"][0]["fileId"], first);

    // Le second compte le retire : le fichier reste au premier.
    bench.ask(
        "musicRemove",
        json!({ "fileIds": [second], "collectionKey": "album:jf:a1" }),
    );
    assert_eq!(list(&bench), json!({ "tracks": [], "collections": [] }));
    assert!(bench.files.exists(FINAL), "le premier compte le garde");
    // Le premier compte (celui du banc) le retrouve, tel qu'il l'avait gardé.
    switch_account(&bench, TEST_USER_ID);
    let back = list(&bench);
    assert_eq!(back["tracks"][0]["fileId"], first);
    assert_eq!(
        back["collections"],
        json!([]),
        "la collection était celle de l'autre compte"
    );
}
