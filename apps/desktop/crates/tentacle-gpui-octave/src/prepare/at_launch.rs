//! AU LANCEMENT, avant la fenêtre : la bascule Vidéo / Octave telle que l'appareil la connaît (le miroir), d'un
//! trait — tout se lit dans le moteur. Dite après la première image, elle poussait toute la colonne vers le bas.
use std::future::Future;
use std::task::{Context, Poll, Waker};

use gpui::App;
use tentacle_gpui_kit::{connectivity, engine};

use super::{Kept, owner_of, switch_shown_for, waiting};

pub fn before_window(cx: &mut App) {
    let Some(prepare) = cx.try_global::<Kept>().map(|kept| kept.0.clone()) else {
        return;
    };
    prepare.update(cx, |prepare, cx| {
        prepare.follow(cx);
        let Some(view) = prepare.session.clone().filter(|_| engine::is_installed(cx)) else {
            return;
        };
        let (client, offline) = (engine::client(cx), connectivity::offline(cx));
        let known = std::pin::pin!(async move {
            let facts = waiting(&client, &owner_of(&view)).await;
            switch_shown_for(&client, &facts, offline).await
        });
        // Pas de réponse sans attendre : la bascule paraîtra comme avant, une image plus tard.
        if let Poll::Ready(Some(told)) = known.poll(&mut Context::from_waker(Waker::noop())) {
            prepare.shown = told["switchShown"] == true;
        }
    });
}
