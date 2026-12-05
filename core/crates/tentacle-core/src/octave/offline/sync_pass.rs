//! QUAND la tenue à jour de la musique gardée passe, et ce qu'elle relit — `syncRunner.ts`
//! (`Pass`, `mergePasses`) et `syncSignals.ts`, règles PURES :
//!
//! - `Full` : tout relire (ouverture, retour du réseau) — c'est aussi là que les titres en échec
//!   d'une playlist gardée repartent (`sync_retry`) ;
//! - `Signals` : la playlist touchée, les jumeaux, et — attentes de l'extension changées — les
//!   playlists de la bibliothèque gardées ;
//! - `Local` : la règle rejouée sur ce qui est su (une fin de transfert), sans rien demander.
//!
//! Les demandes qui arrivent pendant un passage FUSIONNENT en un passage suivant.

use std::collections::BTreeSet;

use serde_json::Value;

/// L'identifiant de « Titres likés » parmi les playlists à relire (`LIKED_PLAYLIST_ID`).
pub const LIKED_ID: &str = "liked";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncPass {
    Full,
    Signals {
        playlists: BTreeSet<String>,
        twins: bool,
        pending: bool,
    },
    Local,
}

impl SyncPass {
    pub fn playlist(id: &str) -> Self {
        SyncPass::Signals {
            playlists: BTreeSet::from([id.to_owned()]),
            twins: false,
            pending: false,
        }
    }
}

/// `mergePasses` : le passage qui couvre les deux.
pub fn merge_passes(a: Option<SyncPass>, b: SyncPass) -> SyncPass {
    match (a, b) {
        (None, b) => b,
        (Some(SyncPass::Local), b) => b,
        (Some(a), SyncPass::Local) => a,
        (Some(SyncPass::Full), _) | (_, SyncPass::Full) => SyncPass::Full,
        (
            Some(SyncPass::Signals {
                playlists,
                twins,
                pending,
            }),
            SyncPass::Signals {
                playlists: more,
                twins: more_twins,
                pending: more_pending,
            },
        ) => SyncPass::Signals {
            playlists: playlists.union(&more).cloned().collect(),
            twins: twins || more_twins,
            pending: pending || more_pending,
        },
    }
}

/// `signalMusicEvent` : ce qu'un évènement `music:*` du serveur demande à la tenue à jour ; `None` : rien.
pub fn pass_of_music_event(event: &Value) -> Option<SyncPass> {
    let count = |name: &str| event[name].as_array().map_or(0, Vec::len);
    match event["type"].as_str()? {
        // `music:enrich` : une suggestion à garder est apparue ou partie (M-18) — la playlist se relit.
        "music:playlist" | "music:enrich" => event["playlistId"].as_str().map(SyncPass::playlist),
        // Un cœur posé ou retiré : « Titres likés », si elle est gardée, se relit.
        "music:userdata" if count("changes") > 0 => Some(SyncPass::playlist(LIKED_ID)),
        // Un ajout ou une mise à jour de la bibliothèque : un titre d'ailleurs a peut-être sa version
        // Jellyfin, et un fichier a peut-être été remplacé — les playlists qui en gardent se relisent.
        "music:library" if count("added") + count("updated") > 0 => Some(SyncPass::Signals {
            playlists: BTreeSet::new(),
            twins: true,
            pending: true,
        }),
        // Les attentes de l'extension ont changé, ou un titre d'ailleurs est arrivé dans la bibliothèque.
        "music:pending" | "music:resolved" => Some(SyncPass::Signals {
            playlists: BTreeSet::new(),
            twins: true,
            pending: true,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn signals(ids: &[&str], twins: bool, pending: bool) -> SyncPass {
        SyncPass::Signals {
            playlists: ids.iter().map(|id| (*id).to_owned()).collect(),
            twins,
            pending,
        }
    }

    #[test]
    fn les_passages_fusionnent_comme_le_typescript() {
        assert_eq!(merge_passes(None, SyncPass::Local), SyncPass::Local);
        assert_eq!(merge_passes(Some(SyncPass::Local), SyncPass::Full), SyncPass::Full);
        assert_eq!(
            merge_passes(Some(signals(&["a"], false, false)), SyncPass::Local),
            signals(&["a"], false, false)
        );
        assert_eq!(
            merge_passes(Some(signals(&["a"], false, false)), SyncPass::Full),
            SyncPass::Full
        );
        assert_eq!(
            merge_passes(Some(signals(&["a"], true, false)), signals(&["b"], false, true)),
            signals(&["a", "b"], true, true)
        );
    }

    #[test]
    fn les_evenements_music_reveillent_ce_qu_il_faut() {
        let playlist = json!({ "type": "music:playlist", "playlistId": "p1" });
        assert_eq!(pass_of_music_event(&playlist), Some(SyncPass::playlist("p1")));
        // Une suggestion d'Enrichir à garder est apparue ou partie : la playlist se relit (M-18).
        let enrich = json!({ "type": "music:enrich", "playlistId": "p1" });
        assert_eq!(pass_of_music_event(&enrich), Some(SyncPass::playlist("p1")));
        let liked = json!({ "type": "music:userdata", "changes": [{}] });
        assert_eq!(pass_of_music_event(&liked), Some(SyncPass::playlist(LIKED_ID)));
        assert_eq!(
            pass_of_music_event(&json!({ "type": "music:userdata", "changes": [] })),
            None
        );
        let added = json!({ "type": "music:library", "added": ["x"], "updated": [], "removed": [] });
        assert_eq!(pass_of_music_event(&added), Some(signals(&[], true, true)));
        assert_eq!(
            pass_of_music_event(&json!({ "type": "music:library", "removed": ["x"] })),
            None
        );
        assert_eq!(
            pass_of_music_event(&json!({ "type": "music:pending" })),
            Some(signals(&[], true, true))
        );
        assert_eq!(pass_of_music_event(&json!({ "type": "music:provider" })), None);
    }
}
