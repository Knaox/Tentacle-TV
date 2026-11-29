//! Octave EN DIRECT, par la porte, contre le Jellyfin jetable du banc (`refonte/BANC.md`) :
//! les pochettes des albums (le bug de Damien : « les noms des albums mais PAS leurs images »),
//! les titres, l'artiste, les favoris, les playlists (créer, insérer, déplacer, renommer, supprimer),
//! la source d'un titre et le rapport d'écoute. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use live::http;
use serde_json::{Value, json};

fn music(call: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "octave", "type": "music", "call": call });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ok(&intent)
}

fn items(page: &Value) -> Vec<Value> {
    page.get("items").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// L'adresse d'une image telle qu'un client la chargerait : absolue, ou relative à JELLYFIN (le seul
/// serveur du direct). `None` : vide.
fn absolute(banc: &live::Banc, url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        url.to_owned()
    } else {
        format!("{}{url}", banc.jellyfin)
    }
}

#[test]
fn octave_in_direct_mode_shows_album_artwork_and_keeps_playlists() {
    let Some(banc) = live::banc() else { return };
    let _engine = live::Engine::start("octave", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);

    let status = music("status", json!({}));
    assert_eq!(status["available"], true, "une bibliothèque de musique : {status}");
    assert_eq!(status["provider"], "jellyfin");
    live::report(&format!("octave/status : {} titres", status["trackCount"]));

    // 1. Les albums et leurs pochettes : 4 illustrés (intégrée, folder.jpg, cover.jpg), 1 témoin sans image.
    let page = music("albums", json!({ "limit": 50 }));
    let albums = items(&page);
    assert!(albums.len() >= 5, "cinq albums au moins : {page}");
    let mut relative = Vec::new();
    for album in &albums {
        let name = album["title"]
            .as_str()
            .or(album["name"].as_str())
            .unwrap_or("?")
            .to_owned();
        let art = album["artworkUrl"].as_str();
        live::report(&format!(
            "album « {name} » : artworkUrl = {}",
            art.map_or("null", |url| if url.starts_with('/') { "relative" } else { "absolue" })
        ));
        if name == "Sans Image" {
            assert!(art.is_none(), "le témoin n'a pas d'image");
            continue;
        }
        let art = art.unwrap_or_else(|| panic!("« {name} » : pas de pochette rendue par le moteur"));
        if !art.starts_with("http") {
            relative.push(name.clone());
        }
        let anonymous = http::get(&absolute(&banc, art), None);
        assert_eq!(anonymous.status, 200, "« {name} » : l'image ne se charge pas");
        assert!(
            anonymous.content_type.starts_with("image/"),
            "« {name} » : {}",
            anonymous.content_type
        );
    }

    // 2. Un album et ses titres (chaque titre porte la pochette de son album).
    let alpha = albums
        .iter()
        .find(|album| album["title"] == "Album Alpha")
        .expect("Album Alpha");
    let detail = music("album", json!({ "id": alpha["jellyfinId"] }));
    let tracks = detail["tracks"].as_array().cloned().unwrap_or_default();
    assert_eq!(tracks.len(), 3, "trois titres : {detail}");
    for track in &tracks {
        assert!(track["artworkUrl"].is_string(), "un titre sans pochette : {track}");
    }

    // 3. L'artiste.
    let artists = items(&music("artists", json!({ "limit": 50 })));
    let un = artists
        .iter()
        .find(|artist| artist["name"] == "Artiste Un")
        .expect("Artiste Un");
    live::report(&format!("artiste « Artiste Un » : imageUrl = {}", un["imageUrl"]));
    let artist = music("artist", json!({ "id": un["jellyfinId"] }));
    live::report(&format!(
        "artiste : {} albums",
        artist["albums"].as_array().map_or(0, Vec::len)
    ));

    // 4. Favori d'un titre, puis « Titres likés ».
    let first = tracks[0]["jellyfinId"].as_str().expect("un titre").to_owned();
    music("setFavorite", json!({ "id": first, "favorite": true }));
    let liked = items(&music("liked", json!({ "limit": 50 })));
    assert!(
        liked.iter().any(|track| track["jellyfinId"] == first.as_str()),
        "le titre aimé est dans « Titres likés »"
    );
    music("setFavorite", json!({ "id": first, "favorite": false }));

    // 5. Playlists : créer, insérer, déplacer, renommer, relire, supprimer.
    let ids: Vec<Value> = tracks.iter().map(|track| track["jellyfinId"].clone()).collect();
    let created = music(
        "createPlaylist",
        json!({ "name": "Recette direct", "itemIds": [ids[0], ids[1]] }),
    );
    let playlist_id = created["jellyfinId"]
        .as_str()
        .expect("l'identifiant de la playlist")
        .to_owned();
    music(
        "insertEntries",
        json!({ "id": playlist_id, "itemIds": [ids[2]], "position": 0 }),
    );
    let read = music("playlist", json!({ "id": playlist_id }));
    let entries = read["entries"].as_array().cloned().unwrap_or_default();
    assert_eq!(entries.len(), 3, "trois entrées : {read}");
    assert_eq!(
        entries[0]["track"]["jellyfinId"].as_str(),
        ids[2].as_str(),
        "inséré en tête"
    );
    // Déplacer la dernière entrée en tête, puis retirer la deuxième.
    let last = entries[2]["entryId"].clone();
    music(
        "moveEntry",
        json!({ "id": playlist_id, "entryId": last, "position": 0 }),
    );
    let moved = music("playlist", json!({ "id": playlist_id }));
    assert_eq!(moved["entries"][0]["entryId"], last, "déplacée en tête");
    music(
        "removeEntry",
        json!({ "id": playlist_id, "entryId": moved["entries"][1]["entryId"] }),
    );
    let removed = music("playlist", json!({ "id": playlist_id }));
    assert_eq!(
        removed["entries"].as_array().map_or(0, Vec::len),
        2,
        "une entrée retirée"
    );
    music(
        "updatePlaylist",
        json!({ "id": playlist_id, "name": "Recette direct (renommée)" }),
    );
    let listed = music("playlists", json!({}));
    live::report(&format!(
        "playlists : {}",
        listed.to_string().contains("Recette direct (renommée)")
    ));
    music("deletePlaylist", json!({ "id": playlist_id }));

    // 6. La source d'un titre et le rapport d'écoute.
    let source = music("source", json!({ "id": first }));
    live::report(&format!(
        "source : {}",
        source
            .as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>().join(","))
            .unwrap_or_default()
    ));
    music(
        "playback",
        json!({ "itemId": first, "positionMs": 0, "event": "start" }),
    );
    music(
        "playback",
        json!({ "itemId": first, "positionMs": 5000, "event": "stop", "completed": false }),
    );

    assert!(
        relative.is_empty(),
        "pochettes en adresse RELATIVE à Jellyfin (le client du direct n'a pas de serveur Tentacle pour la résoudre) : {relative:?}"
    );
}
