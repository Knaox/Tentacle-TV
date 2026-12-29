//! LES RETOURS : du serveur, de l'app devant. Ce qu'un appareil qu'on emporte refait alors, mené par le moteur seul :
//! les droits, le compte (son nom, sa photo et la copie de celle-ci, les trente jours qui repartent), l'état de
//! visionnage dans les deux sens, les langues choisies.

use super::local::OfflineLocalState;
use super::resync::{OfflineSyncScope, sync};
use super::{surface, verdicts};
use crate::accounts::library_prefs::sync_library_prefs;
use crate::context::CoreContext;
use crate::door::Event;
use crate::offline::events::OfflineEvent;
use crate::offline::intents::keep::photograph;
use crate::offline::state::OfflineState;
use crate::session::{SessionAnswer, SessionIntent, UserRefresh};

/// Au retour devant, ce qui a été relu depuis moins que cela vaut encore : le compte, puis ses langues.
const ACCOUNT_EVERY_MS: i64 = 60_000;
const LANGUAGES_EVERY_MS: i64 = 300_000;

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
/// les mêmes relectures, espacées, jamais pendant qu'un titre gardé se regarde.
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
        // Les droits d'abord : un compte lent à répondre ne retarde pas ce qui se montre, ou ne se montre plus.
        if online {
            let _ = verdicts::judge(&task).await;
        }
        if due(&task, online, ACCOUNT_EVERY_MS, |local| &mut local.account_read_ms) {
            read_account(&task).await;
        }
        // La lecture d'un titre gardé n'interroge jamais le serveur pour ses langues, même en ligne.
        if due(&task, online, LANGUAGES_EVERY_MS, |local| &mut local.languages_ms) {
            let _ = sync_library_prefs(&task).await;
        }
        if online {
            prepare(&task).await;
        }
    });
}

/// Est-ce le moment ? Un retour en ligne, toujours ; l'app devant, au plus une fois par `every_ms`.
fn due(
    context: &CoreContext,
    online: bool,
    every_ms: i64,
    last: impl FnOnce(&mut OfflineLocalState) -> &mut Option<i64>,
) -> bool {
    let now_ms = context.now_ms();
    context.with_state(|state: &mut OfflineState| {
        let last = last(&mut state.local);
        let due = online || last.is_none_or(|at| now_ms.saturating_sub(at) >= every_ms);
        if due {
            *last = Some(now_ms);
        }
        due
    })
}

/// Le compte, relu chez Jellyfin. Il a répondu : les trente jours hors ligne repartent d'ici, avec le compte à jour, et la
/// copie de sa photo suit. Pendant un profil, rien : ce qui photographie la session attend celle du compte.
async fn read_account(context: &CoreContext) {
    if super::local::viewer(context).ok().flatten().is_none() {
        return;
    }
    let read = crate::session::handle(context, SessionIntent::RefreshUser).await;
    let Ok(SessionAnswer::RefreshUser(UserRefresh { confirmed, .. })) = read else {
        return;
    };
    let _ = photograph(context, None).await;
    super::expiry::watch(context);
    if confirmed {
        context.events.emit(&Event::Offline(OfflineEvent::AccountConfirmed));
    }
    crate::offline::account_photo::follow(context).await;
}
