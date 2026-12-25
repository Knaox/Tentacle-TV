//! La TAILLE DES CARTES du compte (`home-layout`, `cardDensity`), portée par toute l'app (`cards::density`) : au
//! changement de profil, ce que l'appareil en sait, puis ce que le compte répond ; relue à chaque accueil, un autre
//! appareil a pu la changer. L'accueil lit le même document au même moment : le moteur n'en fait qu'une demande.
use gpui::App;
use tentacle_client::{LibraryAnswer, LibraryIntent, RemoteHomeAnswer, RemoteHomeIntent};
use tentacle_gpui_kit::cards::density;
use tentacle_gpui_kit::{engine, session};

pub fn install(cx: &mut App) {
    let mut shown = None;
    let mut follow = move |cx: &mut App| {
        let now = session::view(cx).map(|view| (view.user_id, view.server_url));
        if now != shown {
            shown = now;
            density::recall(cx);
            read(cx);
        }
    };
    follow(cx);
    session::observe_app(cx, follow);
}

/// Demande au compte la taille qu'il garde ; sans réponse, celle du moment reste.
pub fn read(cx: &mut App) {
    if !engine::is_installed(cx) || session::view(cx).is_none() {
        return;
    }
    let (client, asked) = (engine::client(cx), density::reading());
    cx.spawn(async move |cx| {
        let intent = LibraryIntent::RemoteHome(RemoteHomeIntent::HomeLayout {});
        if let Ok(LibraryAnswer::RemoteHome(RemoteHomeAnswer::HomeLayout(view))) = client.ask(intent).await {
            cx.update(|cx| density::told(&view.layout.card_density, asked, cx));
        }
    })
    .detach();
}
