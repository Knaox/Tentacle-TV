//! LE DÉLAI DE GRÂCE d'un titre retiré d'une playlist gardée. L'avis « Retiré de X — Annuler » reste quelques secondes, et le
//! serveur, lui, a déjà perdu le titre : la tenue à jour, que deux secondes séparent du geste, aurait fait partir le fichier
//! sous l'avis. Une playlist dont un titre vient de partir ne se relit donc qu'une fois l'avis passé, et c'est ce qu'elle dit
//! ALORS qui décide : le titre remis y est, sa copie n'a jamais bougé.
//!
//! - tout retrait qui passe par le moteur ouvre le délai (`net::run`, `lists/playlist_removal.rs`), un autre le repousse ;
//! - « Annuler » le repousse aussi : la playlist ne se relit pas pendant que ses titres reviennent un à un ;
//! - tenue à jour coupée, ce qui a été retiré PAR LE GESTE quitte quand même l'appareil (`removal_plan`) ;
//! - application quittée pendant le délai : le relevé complet du lancement suivant le rattrape.

use std::collections::HashMap;

use super::offline_sync_auto;
use crate::context::CoreContext;
use crate::freshness::pages;
use crate::octave::offline::kept::{KeptMusicTrack, by_key, own_copies};
use crate::octave::offline::removal_plan::removal_of;
use crate::offline::engine::music::library::OfflineMusicCollectionInput;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;

/// Le temps de l'avis (5,6 s au plus long), et un peu plus.
pub const GRACE_MS: u64 = 8_000;

#[derive(Default)]
struct Held {
    /// Avance à chaque geste : seule la dernière attente finit le délai.
    turn: u64,
    /// Ce que le geste a retiré, et que la playlist ne montre plus du tout.
    gone: Vec<String>,
}

/// Les playlists dont un titre vient de partir.
#[derive(Default)]
struct Removals(HashMap<String, Held>);

/// Cette playlist ne se relit pas encore.
pub(super) fn is_held(context: &CoreContext, playlist: &str) -> bool {
    context.read_state(|removals: &Removals| removals.0.contains_key(playlist))
}

/// Le geste commence (ou se poursuit) : rien ne se relit tant que `settle` n'a pas compté le délai.
pub(crate) fn hold(context: &CoreContext, playlist: &str) {
    context.with_state(|removals: &mut Removals| removals.0.entry(playlist.to_owned()).or_default().turn += 1);
}

/// Ce que ce geste a fait partir de la playlist (la clé de chaque titre).
pub(crate) fn note_gone(context: &CoreContext, playlist: &str, keys: Vec<String>) {
    context.with_state(|removals: &mut Removals| removals.0.entry(playlist.to_owned()).or_default().gone.extend(keys));
}

/// « Annuler » : ces titres reviennent.
pub(crate) fn note_back(context: &CoreContext, playlist: &str, keys: &[String]) {
    context.with_state(|removals: &mut Removals| {
        if let Some(held) = removals.0.get_mut(playlist) {
            held.gone.retain(|key| !keys.contains(key));
        }
    });
}

/// Le geste est fini : le délai court à partir d'ici. Sans effet si rien n'est retenu.
pub(crate) fn settle(context: &CoreContext, playlist: &str) {
    let turn = context.with_state(|removals: &mut Removals| {
        let held = removals.0.get_mut(playlist)?;
        held.turn += 1;
        Some(held.turn)
    });
    let Some(turn) = turn else { return };
    let (task, playlist) = (context.clone(), playlist.to_owned());
    context.tasks.spawn(async move {
        task.timers.wait(GRACE_MS).await;
        let gone = task.with_state(|removals: &mut Removals| {
            removals.0.get(&playlist).filter(|held| held.turn == turn)?;
            removals.0.remove(&playlist).map(|held| held.gone)
        });
        let Some(gone) = gone else { return };
        // La tenue à jour relit la playlist et tranche ; coupée, le geste s'applique tel quel.
        if !offline_sync_auto::reread_now(&task, &playlist) && !gone.is_empty() {
            apply(&task, &playlist, &gone).await;
        }
    });
}

/// Une playlist supprimée ne garde plus rien sur l'appareil : sa copie part, sauf les titres que retient autre chose (une
/// autre playlist, un album, le titre gardé seul), et ses pages avec elle. Sans effet si elle n'était pas gardée.
#[allow(dead_code)] // Appelée par la suppression d'une playlist (`playlistDelete`).
pub(crate) async fn release_playlist(context: &CoreContext, playlist: &str) {
    pages::drop_list(context, playlist);
    let key = format!("playlist:jf:{playlist}");
    let Some(OfflineMusicAnswer::MusicList(listed)) = music(context, OfflineMusicIntent::MusicList).await else {
        return;
    };
    let Some(playlist) = listed.collections.iter().find(|one| one.key == key) else {
        return;
    };
    let kept: Vec<KeptMusicTrack> = listed.tracks.into_iter().map(|track| track.track).collect();
    let own = own_copies(&playlist.track_keys, &by_key(&kept), &listed.collections, &key);
    let remove = OfflineMusicIntent::MusicRemove {
        file_ids: own.iter().map(|copy| copy.file_id).collect(),
        collection_key: Some(key),
    };
    music(context, remove).await;
}

async fn music(context: &CoreContext, intent: OfflineMusicIntent) -> Option<OfflineMusicAnswer> {
    music_handle::handle(context, intent).await.ok()
}

async fn apply(context: &CoreContext, playlist: &str, gone: &[String]) {
    let Some(OfflineMusicAnswer::MusicList(listed)) = music(context, OfflineMusicIntent::MusicList).await else {
        return;
    };
    let kept: Vec<KeptMusicTrack> = listed.tracks.into_iter().map(|track| track.track).collect();
    let Some((after, file_ids)) = removal_of(&kept, &listed.collections, &format!("playlist:jf:{playlist}"), gone)
    else {
        return;
    };
    // La collection d'abord : un fichier ne part jamais tant qu'elle le retient.
    let save = OfflineMusicIntent::MusicSaveCollections {
        save: vec![OfflineMusicCollectionInput {
            key: after.key,
            kind: after.kind,
            title: after.title,
            subtitle: after.subtitle,
            cover_item_id: after.cover_item_id,
            track_keys: after.track_keys,
        }],
        remove: Vec::new(),
    };
    if music(context, save).await.is_some() && !file_ids.is_empty() {
        let remove = OfflineMusicIntent::MusicRemove {
            file_ids,
            collection_key: None,
        };
        music(context, remove).await;
    }
}
