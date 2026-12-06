//! La RESYNCHRONISATION des lectures hors ligne — `ConnectivityBinding.tsx` de la référence : une
//! fois en ligne au démarrage (`bootDrained`), puis à chaque retour du réseau (au plus une fois par
//! 5 s, `RECONNECT_DEBOUNCE_MS`), le moteur pousse au serveur les positions lues hors ligne et reprend
//! l'état plus récent du serveur (`syncPlaybackState(uid, "all", { force: true })`), puis PRÉPARE le
//! hors ligne (`prepareOffline` : instantané de « Reprendre », photos d'avant complétées). Jamais
//! pendant une lecture (le moteur le demande à l'appelant) : la fin d'une lecture locale vide elle-même
//! la file (`settleLocalPlayback`). Quand : la règle `ResyncTrigger` du moteur, éprouvée là-bas.
//!
//! Au même tour (retours du 05/12, demande 3) : les langues par bibliothèque changées hors ligne
//! partent au serveur — chacune tranchée contre la sienne, la plus récente gagne — et l'appareil
//! reprend ses photos (préférences, bibliothèques, langues par contenu) pour la prochaine coupure.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::App;
use tentacle_client::{
    AccountsAnswer, AccountsIntent, LibraryPrefsAnswer, LibraryPrefsIntent, OfflineIntent, OfflineSyncIntent,
    OfflineSyncScope,
};
use tentacle_core::offline::rules::sync::{ResyncFacts, ResyncTrigger};
use tentacle_gpui_kit::{connectivity, engine, route, session};

pub fn install(cx: &mut App) {
    // Le déclencheur est une règle du moteur (vague 4M, M-13) : un passage hors ligne reste DÛ tant
    // qu'aucun tour ne l'a soldé — un retour du réseau pendant une lecture n'efface plus la dette.
    let trigger = Rc::new(RefCell::new(ResyncTrigger::new()));
    let born = Instant::now();
    connectivity::on_change(cx, move |cx| {
        // `checking` (pas encore sondé) ne compte ni pour en ligne ni pour hors ligne.
        let Some(view) = connectivity::view(cx) else { return };
        let facts = ResyncFacts {
            online: view.reachable == Some(true) && !view.manual,
            offline: connectivity::offline(cx),
            signed_in: session::view(cx).is_some() && engine::is_installed(cx),
            playing: route::current(cx).path.starts_with("/watch/"),
        };
        let now_ms = i64::try_from(born.elapsed().as_millis()).unwrap_or(i64::MAX);
        if trigger.borrow_mut().observe(facts, now_ms) {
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
                // Les langues par bibliothèque : la file d'abord, puis les photos (sans serveur Tentacle : refusé, rien à faire).
                let prefs = AccountsIntent::LibraryPrefs(LibraryPrefsIntent::LibraryPrefsSync);
                if let Ok(AccountsAnswer::LibraryPrefs(LibraryPrefsAnswer::LibraryPrefsSynced(report))) =
                    client.ask(prefs).await
                {
                    log::info!(
                        "[hors ligne] langues par bibliothèque : {} envoyée(s), {} déjà là, {} gardée(s) par le serveur, {} refusée(s), {} en attente",
                        report.pushed,
                        report.already_there,
                        report.kept_server,
                        report.refused,
                        report.remaining
                    );
                }
            })
            .detach();
        }
    })
    .detach();
}
