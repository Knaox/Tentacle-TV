//! Le RATTRAPAGE de la musique gardée (vague 4K, K-5) : au relevé complet (le lancement, le retour
//! du réseau), une copie restée en ÉCHEC et que quelque chose retient encore (une playlist, un album,
//! un titre gardé seul) repart dans la file — « un titre qui n'a pas été installé s'installe au
//! prochain démarrage ». Un titre que plus rien ne retient n'est pas relancé ; un titre mis en pause
//! par l'utilisateur non plus (ce n'est pas un échec). Les titres qui MANQUENT (aucune copie, ou une
//! copie annulée) sont, eux, regardés par la règle de tenue à jour (`sync_plan`, règle 1).

use super::kept::{KeptMusicCollection, KeptMusicTrack, is_held};

/// Les fichiers en échec à relancer, chacun une fois, dans l'ordre de la liste.
pub fn failed_to_retry(kept: &[KeptMusicTrack], collections: &[KeptMusicCollection]) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    for copy in kept.iter().filter(|copy| copy.status == "error") {
        if is_held(&copy.track_key, collections, None) && !out.contains(&copy.file_id) {
            out.push(copy.file_id);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(file_id: i64, key: &str, status: &str) -> KeptMusicTrack {
        KeptMusicTrack {
            file_id,
            track_key: key.to_owned(),
            status: status.to_owned(),
            ..KeptMusicTrack::default()
        }
    }

    fn playlist(keys: &[&str]) -> KeptMusicCollection {
        KeptMusicCollection {
            key: "playlist:jf:p1".to_owned(),
            kind: "playlist".to_owned(),
            title: "Route".to_owned(),
            subtitle: None,
            cover_item_id: None,
            track_keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            updated_at: 0,
        }
    }

    #[test]
    fn un_echec_retenu_repart_le_reste_ne_bouge_pas() {
        let kept = [
            copy(1, "jf:a", "complete"),
            copy(2, "jf:b", "error"),
            copy(3, "jf:c", "paused"),
            copy(4, "jf:d", "error"),
            copy(5, "jf:e", "queued"),
        ];
        // `jf:d` n'est plus retenu par rien : son échec reste un échec.
        assert_eq!(
            failed_to_retry(&kept, &[playlist(&["jf:a", "jf:b", "jf:c", "jf:e"])]),
            [2]
        );
        assert!(failed_to_retry(&kept, &[]).is_empty());
    }
}
