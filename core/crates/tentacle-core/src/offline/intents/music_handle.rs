//! Le traitement du sujet « musique gardée » : la base du moteur, lue ou
//! écrite d'un trait, pour le compte de l'appareil — la file relancée et
//! `changed` annoncé comme pour un film.

use super::engine_remove;
use super::music::{OfflineMusicAnswer as Answer, OfflineMusicIntent as Intent, OfflineMusicKept};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRoute;
use crate::offline::engine::enqueue::OfflineEnqueueOutcome;
use crate::offline::engine::local_playback::local_source;
use crate::offline::engine::music::keep::{OfflineMusicKeepItem, enqueue_music_batch};
use crate::offline::engine::music::library::{
    OfflineMusicCollectionInput, delete_music_collection, list_music_collections, list_music_for_user,
    music_item_of_key, save_music_collection,
};
use crate::offline::runtime::local::{stored, viewer, with_base, writer};
use crate::offline::runtime::{self};

/// Met le lot en file ; accepté, la collection est gardée et la file relancée.
fn enqueue(
    context: &CoreContext,
    items: Vec<OfflineMusicKeepItem>,
    free_bytes: i64,
    margin_bytes: Option<i64>,
    collection: Option<OfflineMusicCollectionInput>,
) -> Result<OfflineEnqueueOutcome, Refusal> {
    let user_id = writer(context)?;
    // En direct : les pochettes de CE Jellyfin sont acceptées (sans jeton).
    let direct_jellyfin = context
        .jellyfin()
        .ok()
        .filter(|client| client.access().route == JellyfinRoute::Direct)
        .map(|client| client.access().base_url.clone());
    let outcome = runtime::step(context, |opened, now_ms| {
        let margin = margin_bytes.unwrap_or(opened.engine.margin_bytes());
        let db = opened.engine.db();
        let outcome = enqueue_music_batch(
            db,
            &user_id,
            items,
            free_bytes,
            now_ms,
            margin,
            direct_jellyfin.as_deref(),
        )
        .map_err(|error| Refusal(error.code()))?;
        // Refusé en bloc faute de place : rien n'est écrit, la file ne bouge pas.
        if !outcome.accepted {
            return Ok((outcome, Vec::new()));
        }
        if let Some(collection) = &collection {
            stored(save_music_collection(db, &user_id, collection, now_ms))?;
        }
        // « Wi-Fi seulement » en données mobiles : la file attend, comme pour un film.
        let asked = opened.engine.enqueued(now_ms)?;
        Ok((outcome, asked))
    })?;
    if outcome.accepted {
        // La pochette part avec le titre, prise par le moteur lui-même.
        crate::offline::music_covers::spawn(context);
    }
    Ok(outcome)
}

fn list(context: &CoreContext) -> Result<OfflineMusicKept, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(OfflineMusicKept {
            tracks: Vec::new(),
            collections: Vec::new(),
        });
    };
    with_base(context, |opened| {
        let db = opened.engine.db();
        Ok(OfflineMusicKept {
            tracks: stored(list_music_for_user(db, &user_id))?,
            collections: stored(list_music_collections(db, &user_id))?,
        })
    })
}

/// Fichier par fichier, comme `remove` du moteur : le transfert en vol est
/// annulé et attendu, puis le claim du compte part ; la collection ensuite.
async fn remove(context: &CoreContext, file_ids: Vec<i64>, collection_key: Option<String>) -> Result<(), Refusal> {
    let user_id = writer(context)?;
    for file_id in file_ids {
        engine_remove::stop_transfer(context, file_id).await?;
        engine_remove::remove(context, file_id)?;
    }
    if let Some(key) = collection_key {
        with_base(context, |opened| {
            stored(delete_music_collection(opened.engine.db(), &user_id, &key))
        })?;
    }
    runtime::announce_changed(context);
    Ok(())
}

fn save_collections(
    context: &CoreContext,
    save: Vec<OfflineMusicCollectionInput>,
    remove: Vec<String>,
) -> Result<(), Refusal> {
    let user_id = writer(context)?;
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        let db = opened.engine.db();
        for collection in &save {
            stored(save_music_collection(db, &user_id, collection, now_ms))?;
        }
        for key in &remove {
            stored(delete_music_collection(db, &user_id, key))?;
        }
        Ok(())
    })?;
    runtime::announce_changed(context);
    Ok(())
}

/// La copie gardée par ce compte, revérifiée (même règle que `localSource`).
fn source(context: &CoreContext, track_key: &str) -> Result<Option<String>, Refusal> {
    let Some(user_id) = viewer(context)? else {
        return Ok(None);
    };
    let now_ms = context.now_ms();
    with_base(context, |opened| {
        let db = opened.engine.db();
        let Some(item_id) = stored(music_item_of_key(db, track_key))? else {
            return Ok(None);
        };
        let found = stored(local_source(db, &opened.volume, &user_id, &item_id, now_ms))?;
        Ok(found.map(|found| found.absolute_path))
    })
}

pub async fn handle(context: &CoreContext, intent: Intent) -> Result<Answer, Refusal> {
    // La session a changé : à qui appartient le hors ligne est relu d'abord.
    runtime::follow_session(context).await;
    Ok(match intent {
        Intent::MusicEnqueue {
            items,
            free_bytes,
            margin_bytes,
            collection,
        } => Answer::MusicEnqueue(enqueue(context, items, free_bytes, margin_bytes, collection)?),
        Intent::MusicList => Answer::MusicList(list(context)?),
        Intent::MusicRemove {
            file_ids,
            collection_key,
        } => Answer::MusicRemove(remove(context, file_ids, collection_key).await?),
        Intent::MusicSaveCollections { save, remove } => {
            Answer::MusicSaveCollections(save_collections(context, save, remove)?)
        }
        Intent::MusicSource { track_key } => Answer::MusicSource(source(context, &track_key)?),
    })
}
