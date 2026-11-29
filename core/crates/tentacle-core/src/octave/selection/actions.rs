//! Les GESTES d'une sélection de titres — `selection/selectionActions.ts` et `bulkRules.ts` : lesquels s'offrent,
//! dans quel ordre, sous quels mots ; et le cœur groupé. Chaque client ne fait que les RENDRE et les brancher.
//!
//! Ordre : la playlist d'abord (le geste demandé), puis la file (« Lire ensuite », « Ajouter à la file
//! d'attente »), le cœur, et en dernier « Retirer » — destructif, séparé des autres.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Ce que la barre de sélection sait de la sélection (`SelectionActionContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionContext")]
pub struct SelectionContext {
    /// Titres choisis. Aucun : aucun geste (la barre dit seulement « Sélectionnez des titres »).
    pub count: usize,
    /// Au moins un titre choisi peut entrer dans une playlist.
    pub can_add_to_playlist: bool,
    /// Un lecteur est là pour la file ; `in_queue` : la liste EST la file.
    pub can_queue: bool,
    #[serde(default)]
    pub in_queue: bool,
    /// Le cœur : `None` quand aucun titre choisi ne s'aime ; sinon ce que le geste fera.
    #[serde(default)]
    pub like: Option<LikeHint>,
    /// « Retirer d'ici » : une playlist à soi (ou modifiable), la file.
    pub can_remove: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveSelectionLikeHint")]
pub struct LikeHint {
    pub liked: bool,
}

/// Les gestes offerts, dans l'ordre (`selectionActions`).
pub fn selection_actions(context: &SelectionContext) -> Vec<&'static str> {
    if context.count == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if context.can_add_to_playlist {
        out.push("addToPlaylist");
    }
    if context.can_queue && !context.in_queue {
        out.extend(["playNext", "enqueue"]);
    }
    if let Some(like) = context.like {
        out.push(if like.liked { "like" } else { "unlike" });
    }
    if context.can_remove {
        out.push("remove");
    }
    out
}

/// Les mots de chaque geste (espace i18n `music`) : les mêmes partout (`SELECTION_ACTION_LABEL`).
pub fn selection_action_label(id: &str) -> Option<&'static str> {
    Some(match id {
        "addToPlaylist" => "playlist.addTo",
        "playNext" => "track.playNext",
        "enqueue" => "track.addToQueue",
        "like" => "selection.like",
        "unlike" => "selection.unlike",
        "remove" => "playlist.remove",
        _ => return None,
    })
}

/// Le geste destructif : rendu à part (couleur de danger, séparé).
pub fn is_destructive_selection_action(id: &str) -> bool {
    id == "remove"
}

/// Un titre choisi, vu du cœur groupé.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveBulkLikeTrack")]
pub struct BulkLikeTrack {
    pub key: String,
    pub liked: bool,
    pub can_like: bool,
}

/// Ce que devient le cœur groupé (`bulkLikePlan`) : les titres pas encore aimés le deviennent ; si TOUS l'étaient,
/// le geste les retire des likés. Un titre qui ne s'aime pas est laissé de côté.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveBulkLikePlan")]
pub struct LikePlan {
    pub liked: bool,
    pub keys: Vec<String>,
}

pub fn bulk_like_plan(tracks: &[BulkLikeTrack]) -> LikePlan {
    let able: Vec<&BulkLikeTrack> = tracks.iter().filter(|track| track.can_like).collect();
    let not_yet: Vec<String> = able
        .iter()
        .filter(|track| !track.liked)
        .map(|track| track.key.clone())
        .collect();
    if not_yet.is_empty() {
        LikePlan {
            liked: false,
            keys: able.iter().map(|track| track.key.clone()).collect(),
        }
    } else {
        LikePlan {
            liked: true,
            keys: not_yet,
        }
    }
}
