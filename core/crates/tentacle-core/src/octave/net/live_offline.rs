//! La musique gardée HORS LIGNE en direct, éprouvée contre un VRAI Jellyfin —
//! le défaut n° 2 de la recette (« Octave hors ligne en direct ») : sans serveur
//! Tentacle, un titre de la bibliothèque se garde depuis Jellyfin lui-même.
//!
//! L'essai joue la chaîne entière par la porte, sur le Jellyfin JETABLE du banc :
//! la fonction (`octave.offline`, fournie par Jellyfin), le PLAN d'un vrai titre
//! (`octave.music › offlinePlan` : son original, sa taille exacte), la garde
//! (`offline › musicEnqueue`), puis le PILOTE joué à la main — il tire l'adresse
//! que le moteur demande, avec l'en-tête du compte, vérifie que c'est bien le
//! fichier (taille exacte, du son), l'écrit et rend compte. Le titre est alors
//! gardé, et le lecteur d'Octave en retrouve la copie.
//!
//!   . ~/.cache/tentacle-test/refonte/banc/env.sh Knaoxtest
//!   OCTAVE_LIVE_BASE=$BANC_JF_URL OCTAVE_LIVE_TOKEN=$BANC_JF_TOKEN OCTAVE_LIVE_USER=$BANC_JF_USER_ID \
//!     cargo test -p tentacle-core octave::net::live_offline -- --ignored --nocapture
//!
//! Rien n'est écrit chez Jellyfin ; le jeton ne part que dans un en-tête.

use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;

use serde_json::{Value, json};

use super::live_covers::host_on_the_bench;
use super::tests::music;
use crate::host::testing::{TEST_JELLYFIN_URL, TestHost};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::testing::ROOT;
use crate::offline::runtime::testing::use_memory_files;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} manque : voir l'en-tête de ce fichier"))
}

fn offline(host: &TestHost, kind: &str, mut fields: Value) -> Value {
    fields["domain"] = json!("offline");
    fields["type"] = json!(kind);
    let reply = host.ask(fields);
    assert_eq!(reply["status"], "ok", "offline/{kind} : {reply}");
    reply["data"].clone()
}

/// Le pilote : tire l'adresse au nom du compte du banc ; rend (statut, type, octets).
fn download(url: &str, token: &str) -> (u16, String, Vec<u8>) {
    let auth = format!(
        r#"Authorization: MediaBrowser Client="banc-octave", Device="banc", DeviceId="banc-octave-refonte", Version="0.0.0", Token="{token}""#
    );
    let target = std::env::temp_dir().join(format!("octave-live-offline-{}", std::process::id()));
    let output = Command::new("curl")
        .args(["-s", "-m", "120", "-o"])
        .arg(&target)
        .args(["-w", "%{http_code} %{content_type}", "-H", &auth, url])
        .output()
        .expect("curl");
    let raw = String::from_utf8_lossy(&output.stdout).into_owned();
    let (status, kind) = raw.split_once(' ').unwrap_or((&raw, ""));
    let body = std::fs::read(&target).unwrap_or_default();
    let _ = std::fs::remove_file(&target);
    (status.parse().unwrap_or(0), kind.to_owned(), body)
}

#[test]
#[ignore = "banc : demande le Jellyfin jetable de la refonte (voir l'en-tête du fichier)"]
fn in_direct_mode_a_library_track_is_kept_from_jellyfin_itself() {
    let (base, token, user) = (
        env("OCTAVE_LIVE_BASE"),
        env("OCTAVE_LIVE_TOKEN"),
        env("OCTAVE_LIVE_USER"),
    );
    assert!(
        base.starts_with("http://127.0.0.1:"),
        "l'essai ne parle qu'à un Jellyfin LOCAL jetable"
    );
    let host = host_on_the_bench(&base, &token, &user);
    let files = use_memory_files(&host.context());
    let events: Rc<RefCell<Vec<Value>>> = Rc::default();
    let sink = events.clone();
    host.core().subscribe(move |json| {
        let event: Value = serde_json::from_str(json).expect("un évènement est du JSON");
        if event["domain"] == "offline" {
            sink.borrow_mut().push(event);
        }
    });

    // 1. La fonction est là, fournie par Jellyfin.
    let features = host.ask(json!({ "domain": "capabilities", "type": "features" }));
    let kept = features["data"]["features"]
        .as_array()
        .and_then(|all| all.iter().find(|feature| feature["key"] == "octave.offline"))
        .cloned()
        .unwrap_or(Value::Null);
    println!("octave.offline en direct : {kept}");
    assert_eq!(
        kept["available"], true,
        "la musique gardée est offerte en direct : {features}"
    );

    // 2. Un vrai titre du banc, et son plan : l'original de Jellyfin, sa taille exacte.
    let page = music(&host, json!({ "call": "albums", "limit": 50 }));
    let album = page["data"]["items"]
        .as_array()
        .and_then(|albums| albums.iter().find(|album| album["title"] == "Album Alpha"))
        .cloned()
        .expect("l'album « Album Alpha » du banc");
    let detail = music(&host, json!({ "call": "album", "id": album["jellyfinId"] }));
    let track = detail["data"]["tracks"][0].clone();
    let id = track["jellyfinId"]
        .as_str()
        .expect("un titre de la bibliothèque")
        .to_owned();
    let plan = music(&host, json!({ "call": "offlinePlan", "ids": [id] }));
    let planned = plan["data"]["tracks"][0].clone();
    println!("plan : {planned}");
    assert_eq!(planned["path"], json!(format!("/Items/{id}/Download")), "{plan}");
    let expected = planned["expectedSize"].as_i64().expect("une taille exacte");

    // 3. La garde : le moteur hors ligne prend le titre, et demande son transfert.
    offline(
        &host,
        "engineOpen",
        json!({ "dbPath": ":memory:", "mediaRoot": ROOT, "limits": {} }),
    );
    let item = json!({
        "trackKey": format!("jf:{id}"), "origin": "library", "sourcePath": planned["path"],
        "variant": "original", "preset": null, "containerExt": planned["container"],
        "expectedSize": expected, "estimatedSize": null, "title": track["title"], "artist": "Artiste Un",
        "album": album["title"], "albumKey": album["key"], "discNumber": 1, "trackNumber": 1,
        "durationMs": 20_000, "artworkPath": track["artworkUrl"], "trackJson": track.to_string(),
    });
    let outcome = offline(
        &host,
        "musicEnqueue",
        json!({ "items": [item], "freeBytes": 64_i64 * 1024 * 1024 * 1024 }),
    );
    assert_eq!(outcome["accepted"], true, "{outcome}");
    host.settle();
    let transfer = events
        .borrow()
        .iter()
        .find(|event| event["type"] == "transfer")
        .cloned()
        .expect("le moteur demande un transfert");
    let request = &transfer["request"];
    let url = request["url"].as_str().expect("une adresse");
    // L'adresse est celle de CE Jellyfin, sans jeton ; le compte part dans un en-tête.
    assert_eq!(url, format!("{TEST_JELLYFIN_URL}/Items/{id}/Download"));
    let headers = request["headers"].to_string();
    assert!(
        headers.contains("MediaBrowser") || headers.contains("Emby"),
        "le transfert porte l'en-tête du compte : {headers}"
    );

    // 4. Le pilote : il tire le fichier du vrai Jellyfin, et c'est bien LUI.
    let (status, kind, body) = download(&url.replacen(TEST_JELLYFIN_URL, &base, 1), &token);
    println!("pilote : {status} {kind} → {} octets (attendu {expected})", body.len());
    assert_eq!(status, 200, "Jellyfin sert l'original au compte");
    assert!(kind.starts_with("audio/"), "c'est du son ({kind})");
    assert_eq!(body.len() as i64, expected, "la taille est celle du plan");
    let part = request["partPath"].as_str().expect("un .part");
    files.write_bytes(part, &body).expect("le pilote écrit");
    let file_id = transfer["fileId"].clone();
    for (kind, fields) in [
        ("driverHeaders", json!({ "status": status })),
        ("driverTotal", json!({ "totalBytes": body.len() })),
        ("driverBytes", json!({ "bytes": body.len() })),
        (
            "driverOutcome",
            json!({ "outcome": { "kind": "done", "status": status } }),
        ),
    ] {
        let mut fields = fields;
        fields["fileId"] = file_id.clone();
        offline(&host, kind, fields);
    }
    host.settle();

    // 5. Le titre est gardé, et le lecteur d'Octave en retrouve la copie.
    let list = offline(&host, "musicList", json!({}));
    let row = list["tracks"][0].clone();
    println!("gardé : {} — {} ({})", row["title"], row["status"], row["relPath"]);
    assert_eq!(row["status"], "complete", "{list}");
    let source = offline(&host, "musicSource", json!({ "trackKey": format!("jf:{id}") }));
    assert!(source.as_str().is_some_and(|path| path.contains(&id)), "{source}");
}
