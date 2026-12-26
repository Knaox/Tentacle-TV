//! Le RAPPORT d'écoute part au nom du compte d'À PRÉSENT : son client se prend tout de suite, pas quand la tâche de fond
//! s'exécute. Sans cela, l'arrêt dit en changeant de profil serait compté au profil suivant.

use std::future::Future;

use super::direct::Direct;
use super::{MusicCall, MusicProvider, direct_media, music_provider, run, server};
use crate::context::CoreContext;
use crate::session::TentacleClient;

enum Sender {
    Server(TentacleClient),
    Direct(Direct),
}

/// Qui porte ce rapport, si on le sait déjà (en ligne, la configuration du serveur lue).
fn sender(context: &CoreContext) -> Option<Sender> {
    if crate::connectivity::offline_now(context) {
        return None;
    }
    match music_provider(context).ok()? {
        MusicProvider::Tentacle => context.tentacle().ok().map(Sender::Server),
        MusicProvider::Jellyfin => Direct::new(context).ok().map(Sender::Direct),
    }
}

/// Un rapport qui échoue ne dérange pas l'écoute.
pub fn report(
    context: &CoreContext,
    item_id: String,
    position_ms: f64,
    event: &'static str,
    completed: Option<bool>,
) -> impl Future<Output = ()> + 'static {
    let (sender, context) = (sender(context), context.clone());
    async move {
        if let Some(Sender::Direct(direct)) = sender {
            let _ = direct_media::playback(&direct, &item_id, position_ms, event).await;
            return;
        }
        let call = MusicCall::Playback {
            item_id,
            position_ms,
            event: event.to_owned(),
            completed,
        };
        let _ = match sender {
            Some(Sender::Server(client)) => server::send(&client, &call).await,
            _ => run(&context, call).await,
        };
    }
}
