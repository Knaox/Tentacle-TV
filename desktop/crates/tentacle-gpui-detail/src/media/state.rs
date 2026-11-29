//! Ce que la fiche lit de la session : les FONCTIONS du moteur, par leur clé (`core/FEATURES.md`) —
//! jamais une version. Tant qu'on ne sait pas, ni la fonction ni son absence.
use gpui::{App, Context, Subscription};
use tentacle_client::{CapabilitiesAnswer, CapabilitiesEvent, CapabilitiesIntent, Event};
use tentacle_gpui_kit::{engine, session};

/// La fonction est-elle rendue, ici et maintenant ?
pub fn capability(cx: &App, key: &str) -> bool {
    session::features(cx).is_some_and(|features| {
        features.settled
            && features
                .features
                .iter()
                .any(|feature| feature.key == key && feature.available && feature.provider.is_some())
    })
}

/// Les fonctions du serveur arrivent APRÈS le démarrage (le serveur les déclare une fois joint) et
/// peuvent changer : la fiche les suit. La coquille ne les lit qu'au lancement (besoin déposé au
/// socle) ; en attendant, la vue qui en dépend relaie `capabilities/changed` à la session et, si
/// elles ne sont pas encore établies, les redemande.
pub fn follow_capabilities<V: 'static>(cx: &mut Context<V>) -> Subscription {
    if !session::features(cx).is_some_and(|features| features.settled) {
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            if let Ok(CapabilitiesAnswer::Features(features)) = client.ask(CapabilitiesIntent::Features).await {
                let _ = view.update(cx, |_, cx| {
                    session::set_features(Some(features), cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
    engine::on_event(cx, |_, event, cx| {
        if let Event::Capabilities(CapabilitiesEvent::Changed(features)) = event {
            session::set_features(Some(features.clone()), cx);
            cx.notify();
        }
    })
}

/// `cx.notify()` d'une page ne la redessine pas toujours : la page, son hôte (en cache) et les
/// autres vues de la coquille partagent le même nœud de GPUI, et l'invalidation remonte par la
/// DERNIÈRE vue posée sur ce nœud (`view_path_reversed`) — pendant une transition c'est la page
/// QUITTÉE, et la fiche restait à son attente : le fondu révélait une page vide (défaut F-R1 de la
/// recette ; correctif de fond demandé au socle). Un signal de la page redessine donc la fenêtre :
/// la fiche se signale peu (une réponse du moteur, un geste, son entrée) et vit seule à l'écran.
pub fn refresh_on_notify<V: 'static>(cx: &mut Context<V>) -> Subscription {
    cx.observe_self(|_, cx| cx.refresh_windows())
}
