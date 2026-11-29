//! Ce qu'une playlist SUPPRIMÉE libère sur l'appareil — `playlists/offlineRelease.ts` du web (règle de
//! Damien) : supprimer une playlist ne supprime JAMAIS un titre du serveur ; sur l'appareil, seule part la
//! copie gardée UNIQUEMENT à cause de cette playlist. Un titre qu'un album gardé, une autre playlist gardée,
//! les likés gardés ou un titre gardé seul retiennent encore reste là (`isHeld`).

use std::collections::HashSet;

use gpui::App;
use serde_json::Value;

/// La collection de l'appareil qui gardait la playlist, et les fichiers que plus rien ne retient.
pub fn release_of(playlist_id: &str, collections: &Value, tracks: &Value) -> Option<(String, Vec<i64>)> {
    let fold = |id: &str| id.replace('-', "").to_lowercase();
    let list = collections.as_array()?;
    let own = list.iter().find(|collection| {
        collection["kind"].as_str() == Some("playlist")
            && collection["key"]
                .as_str()
                .and_then(|key| key.strip_prefix("playlist:jf:"))
                .is_some_and(|id| fold(id) == fold(playlist_id))
    })?;
    let own_key = own["key"].as_str()?.to_owned();
    let keys_of = |collection: &Value| -> Vec<String> {
        collection["trackKeys"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|key| key.as_str().map(str::to_owned))
            .collect()
    };
    let held = |key: &str| {
        list.iter()
            .filter(|collection| collection["key"].as_str() != Some(own_key.as_str()))
            .any(|collection| keys_of(collection).iter().any(|other| other == key))
    };
    let free: HashSet<String> = keys_of(own).into_iter().filter(|key| !held(key)).collect();
    let files = tracks
        .as_array()
        .into_iter()
        .flatten()
        .filter(|copy| copy["trackKey"].as_str().is_some_and(|key| free.contains(key)))
        .filter_map(|copy| copy["fileId"].as_i64())
        .collect();
    Some((own_key, files))
}

/// Après la suppression : la copie gardée à cause de cette playlist part (rien sinon), sans un avis de plus
/// (celui de la suppression suffit).
pub fn release_playlist(playlist_id: &str, cx: &mut App) {
    let Some(kept) = super::offline::kept(cx) else { return };
    let Some((key, files)) = release_of(playlist_id, &kept.collections, &kept.tracks) else {
        return;
    };
    let intent = serde_json::json!({ "type": "musicRemove", "fileIds": files, "collectionKey": key });
    let Ok(intent) = serde_json::from_value::<tentacle_client::OfflineIntent>(intent) else {
        return;
    };
    let client = tentacle_gpui_kit::engine::client(cx);
    cx.spawn(async move |cx| {
        let _ = client.ask(intent).await;
        cx.update(super::offline::reload);
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::release_of;

    #[test]
    fn only_what_nothing_else_holds_leaves_the_device() {
        let collections = json!([
            { "key": "playlist:jf:AB-CD", "kind": "playlist", "trackKeys": ["t1", "t2"] },
            { "key": "album:jf:x", "kind": "album", "trackKeys": ["t2"] },
        ]);
        let tracks = json!([{ "trackKey": "t1", "fileId": 1 }, { "trackKey": "t2", "fileId": 2 }]);
        assert_eq!(
            release_of("abcd", &collections, &tracks),
            Some(("playlist:jf:AB-CD".to_owned(), vec![1]))
        );
        assert_eq!(release_of("autre", &collections, &tracks), None);
    }
}
