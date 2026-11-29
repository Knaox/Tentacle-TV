//! Le réseau d'Octave EN DIRECT, éprouvé contre un VRAI Jellyfin : le même
//! scénario — écouter, favoris, playlists, source, rapport d'écoute — se joue
//! deux fois. Une fois sur un Jellyfin jetable local, par le test de RELEVÉ
//! (ignoré : il sort de la machine de test), qui note chaque échange ; puis à
//! chaque passage, hors ligne, sur ces échanges rejoués
//! (`core/contract/jellyfin/music_live_*.json`).
//!
//! Refaire le relevé : un Jellyfin jetable avec la petite bibliothèque du banc
//! (dix titres silencieux, quatre albums, trois artistes), puis
//!   OCTAVE_LIVE_BASE=http://127.0.0.1:<port> OCTAVE_LIVE_TOKEN=… OCTAVE_LIVE_USER=… OCTAVE_LIVE_OUT=<dossier> \
//!     cargo test -p tentacle-core octave::net::live -- --ignored
//! et neutraliser les échanges notés avant de les ranger (aucun identifiant ni jeton réel dans le dépôt).

use std::cell::Cell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

use serde_json::{Value, json};

use super::tests::music;
use crate::host::testing::{TEST_JELLYFIN_URL, TEST_USER_ID, TestHost, json_response, path_and_query};

pub(super) type Told = Vec<(&'static str, Value)>;

/// Le scénario, par la porte ; les identifiants viennent des réponses elles-mêmes.
pub(super) fn scenario(host: &TestHost, starting: &dyn Fn(&'static str)) -> Told {
    let mut told: Told = Vec::new();
    let mut ask = |label: &'static str, call: Value| -> Value {
        starting(label);
        let reply = music(host, call);
        told.push((label, reply.clone()));
        reply["data"].clone()
    };
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    ask("status", json!({ "call": "status" }));
    let first = ask("albums-1", json!({ "call": "albums", "limit": 3 }));
    ask(
        "albums-2",
        json!({ "call": "albums", "limit": 3, "cursor": first["cursor"] }),
    );
    ask(
        "albums-recent",
        json!({ "call": "albums", "limit": 2, "sort": "recent" }),
    );
    let album = ask(
        "album",
        json!({ "call": "album", "id": first["items"][0]["jellyfinId"] }),
    );
    let tracks: Vec<String> = album["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| text(&t["jellyfinId"]))
        .collect();
    let artists = ask("artists", json!({ "call": "artists" }));
    let artist = text(&artists["items"][0]["jellyfinId"]);
    ask("artist", json!({ "call": "artist", "id": artist }));
    ask(
        "album-absent",
        json!({ "call": "album", "id": "ffffffffffffffffffffffffffffffff" }),
    );
    // Les favoris : un titre, un album, un artiste ; « Titres likés » ; puis le cœur retiré.
    ask(
        "like-track",
        json!({ "call": "setFavorite", "id": tracks[1], "favorite": true }),
    );
    ask(
        "like-album",
        json!({ "call": "setFavorite", "id": first["items"][0]["jellyfinId"], "favorite": true }),
    );
    ask(
        "like-artist",
        json!({ "call": "setFavorite", "id": artist, "favorite": true }),
    );
    ask("liked", json!({ "call": "liked" }));
    ask(
        "album-liked",
        json!({ "call": "album", "id": first["items"][0]["jellyfinId"] }),
    );
    ask(
        "unlike-track",
        json!({ "call": "setFavorite", "id": tracks[1], "favorite": false }),
    );
    ask("liked-empty", json!({ "call": "liked" }));
    // Les playlists : créer, lire, insérer, déplacer, retirer, réordonner, renommer, supprimer.
    let created = ask(
        "playlist-create",
        json!({ "call": "createPlaylist", "name": "Banc du cœur", "itemIds": [tracks[0], tracks[1]] }),
    );
    let playlist = text(&created["jellyfinId"]);
    ask("playlists", json!({ "call": "playlists" }));
    ask(
        "search-playlist",
        json!({ "call": "search", "q": "Bânc cœ", "limit": 10 }),
    );
    ask(
        "playlist-insert",
        json!({ "call": "insertEntries", "id": playlist, "itemIds": [tracks[2]], "position": 0 }),
    );
    let detail = ask("playlist", json!({ "call": "playlist", "id": playlist }));
    let entries: Vec<String> = detail["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| text(&e["entryId"]))
        .collect();
    ask(
        "playlist-move",
        json!({ "call": "moveEntry", "id": playlist, "entryId": entries[0], "position": 2 }),
    );
    ask(
        "playlist-remove",
        json!({ "call": "removeEntry", "id": playlist, "entryId": entries[1] }),
    );
    let after = ask("playlist-after", json!({ "call": "playlist", "id": playlist }));
    let mut order: Vec<String> = after["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| text(&e["entryId"]))
        .collect();
    order.reverse();
    ask(
        "playlist-reorder",
        json!({ "call": "reorderPlaylist", "id": playlist, "entryIds": order }),
    );
    ask(
        "playlist-rename",
        json!({ "call": "updatePlaylist", "id": playlist, "name": "Banc renommé" }),
    );
    ask("playlist-renamed", json!({ "call": "playlist", "id": playlist }));
    ask("playlist-delete", json!({ "call": "deletePlaylist", "id": playlist }));
    ask("playlists-empty", json!({ "call": "playlists" }));
    // Écouter : la source d'un titre, et le rapport d'écoute du début à la fin.
    ask("source", json!({ "call": "source", "id": tracks[0] }));
    for (label, event, position_ms) in [
        ("report-start", "start", 0),
        ("report-progress", "progress", 1_000),
        ("report-stop", "stop", 2_000),
    ] {
        ask(
            label,
            json!({ "call": "playback", "itemId": tracks[0], "positionMs": position_ms, "event": event, "completed": event == "stop" }),
        );
    }
    ask(
        "like-artist-off",
        json!({ "call": "setFavorite", "id": artist, "favorite": false }),
    );
    ask(
        "like-album-off",
        json!({ "call": "setFavorite", "id": first["items"][0]["jellyfinId"], "favorite": false }),
    );
    // L'accueil (ce qui vient d'être écouté y paraît) et la recherche, par Jellyfin lui-même.
    ask("home", json!({ "call": "home" }));
    ask("search", json!({ "call": "search", "q": "album", "limit": 4 }));
    ask("search-track", json!({ "call": "search", "q": "Brume", "limit": 20 }));
    ask("search-blank", json!({ "call": "search", "q": " ?! ", "limit": 20 }));
    told
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} manque : voir l'en-tête de ce fichier"))
}

#[test]
#[ignore = "relevé : demande un Jellyfin jetable local (voir l'en-tête du fichier)"]
fn record_the_music_exchanges_on_a_disposable_jellyfin() {
    let (base, token, user, out) = (
        env("OCTAVE_LIVE_BASE"),
        env("OCTAVE_LIVE_TOKEN"),
        env("OCTAVE_LIVE_USER"),
        PathBuf::from(env("OCTAVE_LIVE_OUT")),
    );
    assert!(
        base.starts_with("http://127.0.0.1:"),
        "le relevé ne parle qu'à un Jellyfin LOCAL jetable"
    );
    std::fs::create_dir_all(&out).unwrap();
    let host = TestHost::with_direct_session();
    let count = Cell::new(0_u32);
    let folder = out.clone();
    let step = Rc::new(Cell::new(""));
    let current = step.clone();
    host.http.handle(move |request| {
        // Ce que le cœur envoie part tel quel au vrai Jellyfin, sous le compte du banc.
        let sent_path = path_and_query(&request.url).to_owned();
        let url = request.url.replace(TEST_JELLYFIN_URL, &base).replace(TEST_USER_ID, &user);
        let method = format!("{:?}", request.method).to_uppercase();
        let auth = format!(r#"Authorization: MediaBrowser Client="banc-coeur-axe6", Device="banc", DeviceId="banc-coeur-axe6", Version="0.0.0", Token="{token}""#);
        let mut curl = Command::new("curl");
        curl.args(["-s", "-m", "60", "-w", "\n%{http_code}", "-X", &method, &url, "-H", &auth, "-H", "Accept: application/json"]);
        let sent_body = request.body.as_ref().map(|body| String::from_utf8_lossy(body).replace(TEST_USER_ID, &user));
        if let Some(body) = &sent_body {
            curl.args(["-H", "Content-Type: application/json", "--data-binary", body]);
        }
        let output = curl.output().expect("curl");
        let raw = String::from_utf8_lossy(&output.stdout).into_owned();
        let (body, status) = raw.rsplit_once('\n').expect("statut");
        let status: u16 = status.trim().parse().expect("statut");
        let n = count.get() + 1;
        count.set(n);
        let noted = json!({ "step": current.get(), "method": method, "path": sent_path, "status": status, "sent": sent_body, "bodyText": body });
        std::fs::write(folder.join(format!("{n:03}.json")), serde_json::to_string_pretty(&noted).unwrap()).unwrap();
        // Le cœur ne connaît que le compte de la session de test.
        Some(Ok(json_response(status, &body.replace(&user, TEST_USER_ID))))
    });
    let told = scenario(&host, &|label| step.set(label));
    let answers: Vec<Value> = told
        .into_iter()
        .map(|(label, reply)| json!({ "label": label, "reply": reply }))
        .collect();
    std::fs::write(
        out.join("answers.json"),
        serde_json::to_string_pretty(&answers).unwrap(),
    )
    .unwrap();
}
