//! LES PAGES DES PLAYLISTS GARDÉES se relisent à l'ouverture d'Octave et à chaque retour du réseau, même celles que personne ne
//! regarde : hors ligne, chacune s'ouvre dans le DERNIER ordre du compte, même changé sur un autre appareil. Avec elles, la
//! liste des playlists et les rubriques (l'ordre de « Sur cet appareil »).
//!
//! Une à la fois : quelques requêtes légères, jamais une rafale au retour du réseau. Seulement pour qui a déjà des pages gardées
//! (`freshness::pages`) : le bureau, qui n'en a pas ici, ne demande rien.

use crate::context::CoreContext;
use crate::freshness::pages;
use crate::octave::net::{self, MusicCall};
use crate::octave::rows;
use crate::offline::intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use crate::offline::intents::music_handle;

const LIKED: &str = "playlist:liked";

/// Une relecture à la fois.
#[derive(Default)]
struct Rereading(bool);

/// En tâche de fond : ce qui l'a demandée n'attend pas.
pub(super) fn refresh(context: &CoreContext) {
    if crate::connectivity::offline_now(context) || !pages::any(context) {
        return;
    }
    if context.with_state(|running: &mut Rereading| std::mem::replace(&mut running.0, true)) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        reread(&task).await;
        task.with_state(|running: &mut Rereading| running.0 = false);
    });
}

async fn reread(context: &CoreContext) {
    net::capabilities_ready(context).await;
    let has = |capability: &str| context.capabilities.server_has(capability);
    let kept = match music_handle::handle(context, OfflineMusicIntent::MusicList).await {
        Ok(OfflineMusicAnswer::MusicList(kept)) => kept.collections,
        _ => Vec::new(),
    };
    read_rows(context, MusicCall::Playlists).await;
    if has("music.libraryFavorites") {
        read_rows(context, MusicCall::Shelves).await;
    }
    for collection in &kept {
        let list = match collection.key.strip_prefix("playlist:jf:") {
            Some(id) => {
                read_rows(context, MusicCall::Playlist { id: id.to_owned() }).await;
                format!("playlist:{id}")
            }
            None if collection.key == LIKED => "liked".to_owned(),
            None => continue,
        };
        if has("music.listOrder") {
            let call = MusicCall::ListPrefs { key: list };
            if let Ok(prefs) = net::run(context, call.clone()).await {
                pages::keep_call(context, "music", &call, &prefs);
            }
        }
    }
}

async fn read_rows(context: &CoreContext, call: MusicCall) {
    if let Ok(answer) = rows::music_rows(context, call.clone()).await {
        pages::keep_call(context, "musicRows", &call, &answer);
    }
}
