//! GÉRER UNE PLAYLIST — `usePlaylistManageGestures.ts`. La supprimer retire l'OBJET playlist de Jellyfin, rien d'autre :
//! jamais un titre, un fichier ni un album. Ses ajouts en attente s'abandonnent chez l'extension, derrière, quatre à la fois ;
//! un échec n'arrête pas les autres. Sa copie gardée quitte l'appareil. La dupliquer ne copie que ses titres de la
//! bibliothèque : ses attentes n'en sont pas.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness::{Subject, stale};
use crate::library::remote::fetch::join_all;
use crate::octave::door::offline_removal::release_playlist;
use crate::octave::extension::{MusicProvider, gestures, music_extension};
use crate::octave::lists::page::facts;
use crate::octave::net::{self, MusicCall};

/// Les demandes de retrait en vol.
const AT_ONCE: usize = 4;

/// Les attentes de CETTE playlist (`waitingOf`).
async fn waiting_of(context: &CoreContext, provider: &MusicProvider, playlist: &str) -> Vec<String> {
    let fold = |id: &str| id.replace('-', "").to_lowercase();
    let told = gestures::pending(context, provider).await.unwrap_or(Value::Null);
    told["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| {
            item["kind"] == "playlistAdd" && item["playlistId"].as_str().is_some_and(|id| fold(id) == fold(playlist))
        })
        .filter_map(|item| item["operationId"].as_str().map(str::to_owned))
        .collect()
}

async fn abandon(context: &CoreContext, provider: &MusicProvider, operations: &[String]) {
    for some in operations.chunks(AT_ONCE) {
        let mut gone: Vec<std::pin::Pin<Box<dyn Future<Output = bool> + '_>>> = Vec::new();
        for operation in some {
            gone.push(Box::pin(gestures::remove_pending(context, provider, operation)));
        }
        join_all(gone).await;
    }
    stale::say_changed(context, &[Subject::MusicPending]);
}

/// Supprime la playlist ; rend combien d'ajouts en attente s'abandonnent avec elle.
pub async fn playlist_delete(context: &CoreContext, id: &str) -> Result<usize, Refusal> {
    let provider = music_extension(context).await;
    let waiting = match &provider {
        Some(provider) => waiting_of(context, provider, id).await,
        None => Vec::new(),
    };
    net::run(context, MusicCall::DeletePlaylist { id: id.to_owned() }).await?;
    facts::drop_list(context, &format!("playlist:{id}"));
    let count = waiting.len();
    let (task, playlist) = (context.clone(), id.to_owned());
    context.tasks.spawn(async move {
        // Ses titres gardés quittent l'appareil, sauf ce qu'une autre playlist ou un geste y retient encore.
        release_playlist(&task, &playlist).await;
        if let Some(provider) = provider.filter(|_| count > 0) {
            abandon(&task, &provider, &waiting).await;
        }
    });
    Ok(count)
}

/// Une copie : la playlist née, et s'il lui manque des titres qui attendent encore.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePlaylistCopyTold")]
pub struct PlaylistCopyTold {
    pub playlist_id: String,
    pub partial: bool,
}

pub async fn playlist_copy(context: &CoreContext, id: &str, name: &str) -> Result<PlaylistCopyTold, Refusal> {
    let call = MusicCall::DuplicatePlaylist {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let created = net::run(context, call).await?;
    let partial = match music_extension(context).await {
        Some(provider) => !waiting_of(context, &provider, id).await.is_empty(),
        None => false,
    };
    Ok(PlaylistCopyTold {
        playlist_id: created["jellyfinId"]
            .as_str()
            .ok_or(Refusal("octave_unavailable"))?
            .to_owned(),
        partial,
    })
}
