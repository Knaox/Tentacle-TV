//! LES RETOURS : du serveur, de l'app devant. Ce qu'un appareil qu'on emporte refait alors, mené par le moteur seul.

use super::resync::{OfflineSyncScope, sync};
use super::{surface, verdicts};
use crate::context::CoreContext;
use crate::offline::state::OfflineState;

/// PRÉPARER le hors ligne, en ligne : l'instantané de « Reprendre », puis, en tâche de fond, les fiches et
/// les pochettes des titres gardés avant qu'elles ne se gardent. Hors ligne, pendant un profil : rien.
pub async fn prepare(context: &CoreContext) {
    if crate::offline::resume_snapshot::refresh(context).await {
        crate::offline::photo::resume_pending(context);
        crate::offline::music_covers::spawn(context);
    }
}

/// Un RETOUR, mené par le moteur seul sur un appareil qu'on emporte. Le serveur répond de nouveau (ou
/// l'app s'ouvre) : le tour complet, puis tout ce qui se prépare en ligne. L'app revient seulement devant :
/// ses droits et l'état de visionnage, au plus une fois par minute, jamais pendant qu'un titre gardé se regarde.
pub(super) fn on_return(context: &CoreContext, online: bool) {
    let watching = context.read_state(|state: &OfflineState| state.local.now_playing.is_some());
    if crate::connectivity::offline_now(context) || (watching && !online) {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        if online {
            surface::learn(&task).await;
        } else {
            surface::learn_in_front(&task).await;
        }
        let _ = sync(&task, OfflineSyncScope::All, online).await;
        if online {
            let _ = verdicts::judge(&task).await;
            prepare(&task).await;
        }
    });
}
