//! Un titre RETIRÉ d'une playlist gardée, règle PURE — `music/playlistRemoval.ts` : la collection perd le titre, et sa copie
//! part, SAUF si autre chose la retient (une autre playlist gardée, « Titres likés », un album gardé, le titre gardé seul).
//! Un doublon dont une occurrence reste dans la playlist n'est pas donné ici : il n'en est pas parti.

use super::kept::{KeptMusicCollection, KeptMusicTrack, is_held};

/// La collection réécrite, et les copies à retirer ensuite ; `None` : rien ne change.
pub fn removal_of(
    kept: &[KeptMusicTrack],
    collections: &[KeptMusicCollection],
    playlist_key: &str,
    gone: &[String],
) -> Option<(KeptMusicCollection, Vec<i64>)> {
    let at = collections
        .iter()
        .position(|one| one.key == playlist_key && one.kind == "playlist")?;
    let left = |key: &String| !gone.contains(key);
    if collections[at].track_keys.iter().all(left) {
        return None;
    }
    let mut after = collections.to_vec();
    after[at].track_keys.retain(left);
    let files = kept
        .iter()
        .filter(|copy| gone.contains(&copy.track_key) && collections[at].track_keys.contains(&copy.track_key))
        .filter(|copy| copy.status != "canceled" && !is_held(&copy.track_key, &after, None))
        .map(|copy| copy.file_id)
        .collect();
    Some((after.swap_remove(at), files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(file_id: i64, key: &str) -> KeptMusicTrack {
        KeptMusicTrack {
            file_id,
            track_key: key.to_owned(),
            status: "complete".to_owned(),
            ..KeptMusicTrack::default()
        }
    }

    fn collection(key: &str, kind: &str, keys: &[&str]) -> KeptMusicCollection {
        KeptMusicCollection {
            key: key.to_owned(),
            kind: kind.to_owned(),
            title: key.to_owned(),
            subtitle: None,
            cover_item_id: None,
            track_keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            updated_at: 0,
        }
    }

    #[test]
    fn a_removed_track_leaves_unless_something_else_holds_it() {
        let kept = [copy(1, "a"), copy(2, "b"), copy(3, "c")];
        let collections = [
            collection("playlist:jf:p", "playlist", &["a", "b", "c"]),
            collection("track:b", "track", &["b"]),
        ];
        let gone = ["a".to_owned(), "b".to_owned()];
        let (after, files) = removal_of(&kept, &collections, "playlist:jf:p", &gone).expect("un retrait");
        assert_eq!(after.track_keys, ["c"]);
        assert_eq!(files, [1], "b est gardé seul");
    }

    #[test]
    fn nothing_moves_for_a_playlist_that_is_not_kept() {
        let kept = [copy(1, "a")];
        let collections = [collection("album:jf:x", "album", &["a"])];
        assert!(removal_of(&kept, &collections, "playlist:jf:p", &["a".to_owned()]).is_none());
        let other = [collection("playlist:jf:p", "playlist", &["a"])];
        assert!(removal_of(&kept, &other, "playlist:jf:p", &["z".to_owned()]).is_none());
    }
}
