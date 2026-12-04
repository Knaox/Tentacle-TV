//! Un PASSAGE de la tenue à jour de la musique gardée — `syncRunner.ts` (le passage) et `autoSync.ts`
//! (l'application) : relire ce que l'appareil garde, le contenu d'aujourd'hui des playlists gardées
//! (`offline_sync_read.rs`), la forme que le serveur veut pour les titres de la bibliothèque, puis jouer
//! la règle (`syncPlan`, parité) et appliquer ses gestes — garder d'abord, réécrire ce qui retient,
//! retirer en dernier : jamais un titre sans fichier. QUAND un passage part : `offline_sync_auto.rs`.
//!
//! - Une playlist de la bibliothèque se lit avec les titres que l'extension tient encore pour elle :
//!   un titre ajouté par l'extension de musique se garde aussitôt, depuis sa route `offline` (K-4).
//! - Les identités qui changent (`formerIds`) et la version Jellyfin d'un titre d'ailleurs, lue dans
//!   la playlist relue (`sync_twins`), sont les JUMEAUX : la copie d'hier part après celle d'aujourd'hui.
//! - Au relevé complet, un titre en échec que quelque chose retient repart (K-5, `sync_retry`).

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::offline_keep::{OfflineKeepAsk, keep};
use super::offline_sync_read::{library_target, read_pending, read_playlists, read_wanted};
use super::queue::QueueEnv;
use crate::context::CoreContext;
use crate::octave::offline::kept::KeptMusicTrack;
use crate::octave::offline::kept_renames::renames_of;
use crate::octave::offline::rules::{MusicOfflineSurface, can_keep_track};
use crate::octave::offline::sync_pass::SyncPass;
use crate::octave::offline::sync_plan::{SyncInputs, WantedForm, plan_sync};
use crate::octave::offline::sync_retry::failed_to_retry;
use crate::octave::offline::sync_twins::twins_in_playlists;
use crate::octave::track::{Track, TrackRef};
use crate::offline::engine::music::library::OfflineMusicCollectionInput;
use crate::offline::intents::engine::OfflineEngineIntent;
use crate::offline::intents::engine_handle;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncRunAsk {
    pub surface: MusicOfflineSurface,
    #[serde(default)]
    pub full: bool,
    /// Les playlists à relire (leurs identifiants), un signal.
    #[serde(default)]
    pub playlists: Vec<String>,
    /// L'espace libre du disque, mesuré par l'hôte.
    pub free_bytes: i64,
    #[serde(default)]
    pub env: QueueEnv,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncRunTold {
    pub kept: i64,
    pub removed: i64,
    pub collections: i64,
    /// Titres en échec relancés (relevé complet).
    #[serde(default)]
    pub retried: i64,
}

/// Ce que les passages d'avant ont su (`SyncRunner.twins`, `wanted`) : la règle rejouée s'en sert.
#[derive(Default)]
struct KeptSyncMemory {
    wanted: Vec<(String, WantedForm)>,
    twins: HashMap<String, TrackRef>,
}

/// La porte d'avant (`offlineSyncRun`) : un passage demandé par l'hôte.
pub async fn run(context: &CoreContext, ask: OfflineSyncRunAsk) -> OfflineSyncRunTold {
    let pass = if ask.full {
        SyncPass::Full
    } else if ask.playlists.is_empty() {
        SyncPass::Local
    } else {
        SyncPass::Signals {
            playlists: ask.playlists.iter().cloned().collect(),
            twins: false,
            pending: false,
        }
    };
    run_pass(context, &pass, &ask.surface, ask.free_bytes, ask.env).await
}

async fn music(context: &CoreContext, intent: OfflineMusicIntent) -> Option<OfflineMusicAnswer> {
    music_handle::handle(context, intent).await.ok()
}

async fn retry_failed(
    context: &CoreContext,
    kept: &[KeptMusicTrack],
    collections: &[crate::octave::offline::kept::KeptMusicCollection],
) -> i64 {
    let mut retried = 0;
    for file_id in failed_to_retry(kept, collections) {
        if engine_handle::handle(context, OfflineEngineIntent::Resume { file_id })
            .await
            .is_ok()
        {
            retried += 1;
        }
    }
    retried
}

pub async fn run_pass(
    context: &CoreContext,
    pass: &SyncPass,
    surface: &MusicOfflineSurface,
    free_bytes: i64,
    env: QueueEnv,
) -> OfflineSyncRunTold {
    let Some(OfflineMusicAnswer::MusicList(listed)) = music(context, OfflineMusicIntent::MusicList).await else {
        return OfflineSyncRunTold::default();
    };
    let kept: Vec<KeptMusicTrack> = listed.tracks.into_iter().map(|track| track.track).collect();
    let collections = listed.collections;
    if kept.is_empty() && collections.is_empty() {
        return OfflineSyncRunTold::default();
    }
    let only: Option<BTreeSet<String>> = match pass {
        SyncPass::Signals { playlists, pending, .. } => {
            let mut only = playlists.clone();
            if *pending {
                only.extend(
                    collections
                        .iter()
                        .filter_map(|c| library_target(&c.key))
                        .map(str::to_owned),
                );
            }
            Some(only)
        }
        _ => None,
    };
    let mut playlists = HashMap::new();
    if matches!(pass, SyncPass::Full) || only.as_ref().is_some_and(|only| !only.is_empty()) {
        // Les attentes UNE fois par passage : les playlists s'y complètent, les identités changées s'y lisent.
        let pending = read_pending(context).await;
        playlists = read_playlists(context, &collections, only.as_ref(), pending.as_ref()).await;
        let mut learned = pending.map_or_else(Vec::new, |pending| renames_of(&pending.items));
        learned.extend(twins_in_playlists(&kept, &collections, &playlists));
        context.with_state(|memory: &mut KeptSyncMemory| {
            for (former, today) in learned {
                // La version Jellyfin d'un titre fait foi : jamais remplacée par une autre identité d'ailleurs.
                let library = |track: &TrackRef| track.truthy("jellyfinId");
                if memory
                    .twins
                    .get(&former)
                    .is_none_or(|known| !library(known) || library(&today))
                {
                    memory.twins.insert(former, today);
                }
            }
        });
    }
    let mut told = OfflineSyncRunTold::default();
    // La forme voulue (et la taille du fichier d'aujourd'hui) : au relevé complet, et quand la bibliothèque
    // a changé (`music:library` : un fichier remplacé par une meilleure qualité se voit là, K-6).
    if matches!(pass, SyncPass::Full | SyncPass::Signals { twins: true, .. }) {
        let wanted = read_wanted(context, &kept).await;
        context.with_state(|memory: &mut KeptSyncMemory| memory.wanted = wanted);
    }
    if matches!(pass, SyncPass::Full) {
        told.retried = retry_failed(context, &kept, &collections).await;
    }
    let (wanted, twins) = context.read_state(|memory: &KeptSyncMemory| (memory.wanted.clone(), memory.twins.clone()));
    let book = env.book();
    let input = SyncInputs {
        kept: &kept,
        collections: &collections,
        playlists: &playlists,
        twins: &twins,
        wanted: &wanted,
    };
    let actions = plan_sync(&input, |track: &Track| can_keep_track(track, surface, &book));
    if !actions.keep.is_empty() {
        let keep_ask = OfflineKeepAsk {
            tracks: actions.keep.clone(),
            collection: None,
            free_bytes,
            surface: None,
            env,
        };
        told.kept = keep(context, keep_ask).await.count;
    }
    if !actions.save_collections.is_empty() || !actions.remove_collections.is_empty() {
        let save = actions
            .save_collections
            .iter()
            .map(|collection| OfflineMusicCollectionInput {
                key: collection.key.clone(),
                kind: collection.kind.clone(),
                title: collection.title.clone(),
                subtitle: collection.subtitle.clone(),
                cover_item_id: collection.cover_item_id.clone(),
                track_keys: collection.track_keys.clone(),
            })
            .collect();
        let intent = OfflineMusicIntent::MusicSaveCollections {
            save,
            remove: actions.remove_collections.clone(),
        };
        if music(context, intent).await.is_some() {
            told.collections = (actions.save_collections.len() + actions.remove_collections.len()) as i64;
        }
    }
    if !actions.remove_file_ids.is_empty() {
        let intent = OfflineMusicIntent::MusicRemove {
            file_ids: actions.remove_file_ids.clone(),
            collection_key: None,
        };
        if music(context, intent).await.is_some() {
            told.removed = actions.remove_file_ids.len() as i64;
        }
    }
    told
}
