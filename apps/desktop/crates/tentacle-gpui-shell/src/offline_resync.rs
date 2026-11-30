//! La RESYNCHRONISATION des lectures hors ligne — `ConnectivityBinding.tsx` de la référence : une
//! fois en ligne au démarrage (`bootDrained`), puis à chaque retour du réseau (au plus une fois par
//! 5 s, `RECONNECT_DEBOUNCE_MS`), le moteur pousse au serveur les positions lues hors ligne et reprend
//! l'état plus récent du serveur (`syncPlaybackState(uid, "all", { force: true })`), puis PRÉPARE le
//! hors ligne (`prepareOffline` : instantané de « Reprendre », photos d'avant complétées). Jamais
//! pendant une lecture (le moteur le demande à l'appelant).
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::App;
use tentacle_client::{OfflineIntent, OfflineSyncIntent, OfflineSyncScope};
use tentacle_gpui_kit::{connectivity, engine, route, session};

const DEBOUNCE: Duration = Duration::from_secs(5);

/// Faut-il un tour maintenant ? PUR, testé : en ligne, une session, pas de lecture, et (premier tour
/// de la vie de l'app, ou retour du réseau) hors du délai de garde.
fn due(
    online: bool,
    was_offline: bool,
    first: bool,
    signed_in: bool,
    playing: bool,
    since_last: Option<Duration>,
) -> bool {
    online && signed_in && !playing && (first || was_offline) && since_last.is_none_or(|elapsed| elapsed >= DEBOUNCE)
}

pub fn install(cx: &mut App) {
    let was_offline = Rc::new(Cell::new(false));
    let first = Rc::new(Cell::new(true));
    let last: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    connectivity::on_change(cx, move |cx| {
        // `checking` (pas encore sondé) ne compte ni pour en ligne ni pour hors ligne.
        let Some(view) = connectivity::view(cx) else { return };
        let online = view.reachable == Some(true) && !view.manual;
        let offline = connectivity::offline(cx);
        let playing = route::current(cx).path.starts_with("/watch/");
        let signed_in = session::view(cx).is_some() && engine::is_installed(cx);
        if due(
            online,
            was_offline.get(),
            first.get(),
            signed_in,
            playing,
            last.get().map(|at| at.elapsed()),
        ) {
            first.set(false);
            last.set(Some(Instant::now()));
            let client = engine::client(cx);
            cx.spawn(async move |_| {
                let intent = OfflineSyncIntent::SyncPlaybackState {
                    scope: OfflineSyncScope::All,
                    force: Some(true),
                };
                let result = client.ask(OfflineIntent::Sync(Box::new(intent))).await;
                log::info!(
                    "[hors ligne] resynchronisation des lectures : {}",
                    if result.is_ok() { "faite" } else { "refusée" }
                );
                // Puis PRÉPARER le hors ligne (vague 4I) : l'instantané de « Reprendre » tel que l'en ligne
                // le montre, et la photo complète des titres gardés avant elle (en tâche de fond du moteur).
                let prepare = OfflineSyncIntent::PrepareOffline;
                let _ = client.ask(OfflineIntent::Sync(Box::new(prepare))).await;
            })
            .detach();
        }
        if online || offline {
            was_offline.set(offline);
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{DEBOUNCE, due};
    use std::time::Duration;

    #[test]
    fn un_tour_au_demarrage_puis_a_chaque_retour_du_reseau() {
        assert!(due(true, false, true, true, false, None));
        assert!(!due(true, false, false, true, false, Some(DEBOUNCE)));
        assert!(due(true, true, false, true, false, Some(DEBOUNCE)));
    }

    #[test]
    fn jamais_hors_ligne_sans_session_pendant_une_lecture_ni_dans_le_delai() {
        assert!(!due(false, true, true, true, false, None));
        assert!(!due(true, true, true, false, false, None));
        assert!(!due(true, true, true, true, true, None));
        assert!(!due(true, true, false, true, false, Some(Duration::from_secs(1))));
    }
}
