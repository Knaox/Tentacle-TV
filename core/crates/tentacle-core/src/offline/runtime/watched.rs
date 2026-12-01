//! « VU / NON VU » tenu par l'APPAREIL (J-5) : le geste « Marquer comme vu / non vu » d'un titre
//! gardé, ou d'une saison / série dont l'appareil garde des épisodes, quand le serveur ne l'entend
//! pas. L'état local change tout de suite (les listes se relisent) ; un rapport rejoint la file et
//! repart au RETOUR en ligne (`resync`) — jamais avant (I-11).
//!
//! - Un TITRE : son rapport à lui (« vu » → `PlayedItems` POST ; « non vu » → DELETE).
//! - Une SAISON, une SÉRIE : chaque épisode GARDÉ suit localement ; UN rapport au nom du dossier,
//!   que le drain rejoue comme le geste d'en ligne (tout le dossier chez le serveur), sauf pour les
//!   épisodes que le serveur a vus APRÈS (dernier écrivain gagne, épisode par épisode).

use super::local::{announce_playback_changed, stored, with_base};
use super::purge;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::offline::engine::local_playback::set_playback_state;
use crate::offline::engine::purge::schedule_on_played;
use crate::offline::engine::report_queue::{mark_unplayed, queue_report, set_unplayed};

/// Ce que vise le geste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatchedTarget {
    /// Un film ou un épisode gardé.
    Title(String),
    /// Une saison ou une série : son identifiant, et ses épisodes GARDÉS.
    Folder { id: String, episodes: Vec<String> },
}

/// « Vu » LOCAL d'un épisode : position à zéro, vu (jamais redescendu), échéance d'auto-suppression
/// posée comme à la fin d'une lecture.
fn played_here(
    db: &rusqlite::Connection,
    user_id: &str,
    item_id: &str,
    queue: bool,
    now_ms: i64,
) -> crate::offline::engine::db::DbResult<()> {
    set_playback_state(db, user_id, item_id, 0, true, queue, now_ms)?;
    schedule_on_played(db, user_id, item_id, now_ms)
}

/// Écrit le geste d'UNE cible dans la base.
fn write(
    db: &rusqlite::Connection,
    user_id: &str,
    target: &WatchedTarget,
    played: bool,
    now_ms: i64,
) -> crate::offline::engine::db::DbResult<()> {
    match target {
        WatchedTarget::Title(item_id) if played => played_here(db, user_id, item_id, true, now_ms),
        WatchedTarget::Title(item_id) => mark_unplayed(db, user_id, item_id, now_ms),
        WatchedTarget::Folder { id, episodes } => {
            for episode in episodes {
                if played {
                    played_here(db, user_id, episode, false, now_ms)?;
                } else {
                    set_unplayed(db, user_id, episode, now_ms)?;
                }
            }
            queue_report(db, user_id, id, 0, played, !played, now_ms)
        }
    }
}

/// Pose le geste sur chaque cible pour `user_id` (le compte de l'appareil), puis annonce UNE fois.
pub fn set_watched(
    context: &CoreContext,
    user_id: &str,
    targets: &[WatchedTarget],
    played: bool,
) -> Result<(), Refusal> {
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        let db = opened.engine.db();
        targets
            .iter()
            .try_for_each(|target| stored(write(db, user_id, target, played, now_ms)))
    })?;
    announce_playback_changed(context);
    // Une échéance vient de naître (vu) ou de tomber (non vu) : la purge se recale.
    purge::arm(context);
    Ok(())
}
