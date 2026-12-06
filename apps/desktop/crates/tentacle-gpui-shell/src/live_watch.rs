//! LA VEILLE EN DIRECT dès la séance ouverte (retours du 06/12, « Continuer de regarder ») : en
//! direct, la socket du compte chez Jellyfin ; avec un serveur Tentacle, son canal. C'est par elle
//! que l'accueil apprend ce qui change AILLEURS (un titre lu sur le web ou le téléphone entre dans
//! « Reprendre », un « vu » l'en sort) — `homeUpdate`, que chaque rangée écoute.
//!
//! Seul le lecteur la démarrait (`stage/outage.rs`, pour la santé de Jellyfin) : en direct, tant
//! qu'on n'avait rien lu depuis le lancement, aucune socket n'était ouverte et l'accueil ne suivait
//! rien. `liveStart` est sans effet quand elle tourne déjà ; on ne la redemande qu'à un compte
//! nouveau, et jamais hors ligne (la sonde du mode hors ligne s'en charge, et le retour du réseau
//! la redemande).
use std::sync::Mutex;

use gpui::App;
use tentacle_client::{LibraryIntent, LiveSessionIntent};
use tentacle_gpui_kit::{connectivity, engine, session};

/// Le compte pour lequel la veille a été demandée (`None` : aucun, ou hors ligne depuis).
static ASKED_FOR: Mutex<Option<String>> = Mutex::new(None);

pub fn install(cx: &mut App) {
    start_if_signed_in(cx);
    session::observe_app(cx, start_if_signed_in);
    connectivity::on_change(cx, start_if_signed_in).detach();
}

fn start_if_signed_in(cx: &mut App) {
    let mut asked = ASKED_FOR.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let user = session::view(cx).map(|view| view.user_id);
    if connectivity::offline(cx) || user.is_none() || !engine::is_installed(cx) {
        *asked = None;
        return;
    }
    if *asked == user {
        return;
    }
    *asked = user;
    let client = engine::client(cx);
    cx.foreground_executor()
        .spawn(async move {
            let _ = client
                .ask(LibraryIntent::LiveSession(LiveSessionIntent::LiveStart {}))
                .await;
        })
        .detach();
}
