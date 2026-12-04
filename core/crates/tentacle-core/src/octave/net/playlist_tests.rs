//! Les playlists en direct, contre le faux Jellyfin de `fake_playlist.rs` : la
//! pagination d'une très grande playlist, la réécriture de l'ordre par la fin.

use serde_json::{Value, json};

use super::fake_playlist::{Fake, PLAYLIST, fake, item_id};
use super::tests::music;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_JELLYFIN_URL, TestHost};

fn order(shelf: &Fake) -> Vec<usize> {
    shelf
        .borrow()
        .entries
        .iter()
        .map(|(_, item)| usize::from_str_radix(item, 16).unwrap())
        .collect()
}

fn items(reply: &Value) -> Vec<String> {
    let entries = reply["data"]["entries"]
        .as_array()
        .expect("une playlist et ses entrées");
    entries
        .iter()
        .map(|entry| entry["track"]["jellyfinId"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_very_large_playlist_is_read_page_by_page_and_comes_back_whole() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 1_203);
    let detail = music(&host, json!({ "call": "playlist", "id": PLAYLIST }));
    let entries = detail["data"]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1_203);
    assert_eq!(
        entries[1_202],
        json!({ "entryId": "e1202", "position": 1_202, "track": entries[1_202]["track"] })
    );
    assert_eq!(entries[1_202]["track"]["key"], format!("jf:{}", item_id(1_202)));
    assert_eq!(detail["data"]["trackCount"], 1_203);
    assert_eq!(detail["data"]["description"], "Pour la route");
    assert_eq!(detail["data"]["editable"], true);
    // Trois pages de 500, et pas une fiche de fichier pour 1 203 titres.
    assert_eq!(
        shelf.borrow().asked_fields,
        ["ProviderIds", "ProviderIds", "ProviderIds"]
    );
    assert_eq!(entries[0]["track"]["format"], Value::Null);
}

#[test]
fn a_small_playlist_carries_the_real_format_of_its_tracks() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 3);
    let detail = music(&host, json!({ "call": "playlist", "id": PLAYLIST }));
    assert_eq!(shelf.borrow().asked_fields, ["ProviderIds,MediaSources"]);
    assert_eq!(detail["data"]["entries"][2]["track"]["format"]["codec"], "flac");
}

#[test]
fn inserting_moving_removing_and_reordering_rewrite_the_tail_like_the_server() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 5);
    // En tête : deux nouveaux, et un titre déjà là qui change de place.
    let inserted = music(
        &host,
        json!({ "call": "insertEntries", "id": PLAYLIST, "itemIds": [item_id(8), item_id(3), item_id(9)], "position": 0 }),
    );
    assert_eq!(order(&shelf), [8, 3, 9, 0, 1, 2, 4]);
    assert_eq!(items(&inserted), [8, 3, 9, 0, 1, 2, 4].map(item_id));
    // À la fin, sans position : rien à réécrire, un seul ajout.
    let appends = shelf.borrow().appends;
    music(
        &host,
        json!({ "call": "insertEntries", "id": PLAYLIST, "itemIds": [item_id(7)] }),
    );
    assert_eq!(order(&shelf), [8, 3, 9, 0, 1, 2, 4, 7]);
    assert_eq!(shelf.borrow().appends, appends + 1);

    let last = shelf.borrow().entries.last().unwrap().0.clone();
    music(
        &host,
        json!({ "call": "moveEntry", "id": PLAYLIST, "entryId": last, "position": 1 }),
    );
    assert_eq!(order(&shelf), [8, 7, 3, 9, 0, 1, 2, 4]);

    let second = shelf.borrow().entries[1].0.clone();
    let removed = music(
        &host,
        json!({ "call": "removeEntry", "id": PLAYLIST, "entryId": second }),
    );
    assert_eq!(order(&shelf), [8, 3, 9, 0, 1, 2, 4]);
    assert_eq!(items(&removed).len(), 7);

    let reversed: Vec<String> = shelf
        .borrow()
        .entries
        .iter()
        .rev()
        .map(|(entry, _)| entry.clone())
        .collect();
    let reordered = music(
        &host,
        json!({ "call": "reorderPlaylist", "id": PLAYLIST, "entryIds": reversed }),
    );
    assert_eq!(reordered["data"], json!({ "ok": true }));
    assert_eq!(order(&shelf), [4, 2, 1, 0, 9, 3, 8]);

    for call in [
        json!({ "call": "moveEntry", "id": PLAYLIST, "entryId": "absente", "position": 0 }),
        json!({ "call": "removeEntry", "id": PLAYLIST, "entryId": "absente" }),
    ] {
        assert_eq!(music(&host, call)["code"], "octave_not_found");
    }
}

#[test]
fn moving_the_last_track_of_a_large_playlist_to_the_top_goes_by_bounded_batches() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 1_203);
    music(
        &host,
        json!({ "call": "moveEntry", "id": PLAYLIST, "entryId": "e1202", "position": 0 }),
    );
    let mut expected: Vec<usize> = vec![1_202];
    expected.extend(0..1_202);
    assert_eq!(order(&shelf), expected);
    // Tout part de la tête : 1 203 entrées retirées puis remises, par lots de 100.
    assert_eq!((shelf.borrow().deletes, shelf.borrow().appends), (13, 13));
}

#[test]
fn a_failure_halfway_puts_back_what_was_already_removed() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 250);
    shelf.borrow_mut().fail_delete = Some(2);
    let moved = music(
        &host,
        json!({ "call": "moveEntry", "id": PLAYLIST, "entryId": "e249", "position": 0 }),
    );
    assert_eq!(moved, json!({ "status": "refused", "code": "octave_unavailable" }));
    let mut after = order(&shelf);
    assert_eq!(after.len(), 250, "aucun titre n'est perdu");
    after.sort_unstable();
    assert_eq!(after, (0..250).collect::<Vec<_>>());
}

#[test]
fn playlists_are_listed_created_renamed_and_deleted_and_a_refusal_is_said() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 2);
    host.http.json(
        HttpMethod::Get,
        "/Items",
        200,
        &json!({ "Items": [
            { "Id": PLAYLIST, "Type": "Playlist", "Name": "Route", "MediaType": "Audio", "ChildCount": 2, "CanDelete": true, "ImageTags": { "Primary": "img" }, "UserData": { "IsFavorite": true } },
            { "Id": item_id(77), "Type": "Playlist", "Name": "Clips", "MediaType": "Video" },
            { "Id": item_id(78), "Type": "Playlist", "Name": "Sans média" },
        ] })
        .to_string(),
    );
    let listed = music(&host, json!({ "call": "playlists" }));
    let names: Vec<&str> = listed["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|playlist| playlist["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["Route", "Sans média"],
        "les playlists de vidéos ne sont pas d'Octave"
    );
    assert_eq!(
        listed["data"][0]["artworkUrl"],
        format!("{TEST_JELLYFIN_URL}/Items/{PLAYLIST}/Images/Primary?tag=img")
    );

    let created = music(
        &host,
        json!({ "call": "createPlaylist", "name": "  Route  ", "itemIds": [item_id(0)] }),
    );
    assert_eq!(created["data"]["jellyfinId"], PLAYLIST);
    assert_eq!(
        music(&host, json!({ "call": "createPlaylist", "name": " ", "itemIds": [] }))["code"],
        "octave_invalid_input"
    );

    let renamed = music(
        &host,
        json!({ "call": "updatePlaylist", "id": PLAYLIST, "name": " Nuit " }),
    );
    assert_eq!(
        (renamed["data"]["name"].clone(), shelf.borrow().name.clone()),
        (json!("Nuit"), "Nuit".to_owned())
    );
    let described = music(
        &host,
        json!({ "call": "updatePlaylist", "id": PLAYLIST, "description": "x" }),
    );
    assert_eq!(
        described["code"], "octave_direct_unsupported",
        "Jellyfin ne laisse pas un compte écrire ce champ"
    );

    shelf.borrow_mut().forbidden = true;
    let refused = music(
        &host,
        json!({ "call": "insertEntries", "id": PLAYLIST, "itemIds": [item_id(5)] }),
    );
    assert_eq!(refused, json!({ "status": "refused", "code": "octave_forbidden" }));

    assert_eq!(
        music(&host, json!({ "call": "deletePlaylist", "id": PLAYLIST }))["data"],
        json!({ "ok": true })
    );
    assert_eq!(
        music(&host, json!({ "call": "playlist", "id": "pas-un-identifiant" }))["code"],
        "octave_not_found"
    );
}

/// Vague 4L (priorité du lot) : Jellyfin 10.11 applique ses retraits APRÈS avoir répondu ; un glisser au milieu d'une
/// grande playlist enchaînait l'ajout sur des retraits pas encore appliqués — des titres perdus ici, des DOUBLONS chez
/// un vrai Jellyfin (1 500 → 2 033). Chaque écriture attend désormais d'être vue.
#[test]
fn a_drag_in_the_middle_waits_for_jellyfin_to_show_each_write() {
    let host = TestHost::with_direct_session();
    let shelf = fake(&host, 240);
    shelf.borrow_mut().lazy = true;
    let mut wanted: Vec<usize> = (0..240).collect();
    let taken = wanted.remove(120);
    wanted.insert(122, taken);
    let entry_ids: Vec<String> = wanted.iter().map(|n| format!("e{n}")).collect();
    let told = music(
        &host,
        json!({ "call": "reorderPlaylist", "id": PLAYLIST, "entryIds": entry_ids }),
    );
    assert_eq!(told["status"], "ok", "{told}");
    // Une lecture applique ce qui attend encore, comme Jellyfin finit par le faire.
    music(&host, json!({ "call": "playlist", "id": PLAYLIST }));
    assert_eq!(order(&shelf), wanted, "ni titre perdu, ni doublon, l'ordre glissé");
}
